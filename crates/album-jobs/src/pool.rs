//! A fixed set of worker threads that runs keyed tasks, highest priority first.
//!
//! Keys make work idempotent (a photo's thumbnail is queued once) and let the grid raise the
//! photos on screen with [`Pool::set_visible`] without submitting them again. Within one priority,
//! tasks run in the order they were submitted.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

/// Higher runs first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    /// Work nobody is waiting for, such as large previews of photos off screen.
    Background,
    /// Grid thumbnails.
    Thumbnail,
    /// Photos on screen right now (see [`Pool::set_visible`]).
    Visible,
    /// The photo the user just opened.
    Interactive,
}

pub type Task = Box<dyn FnOnce() + Send + 'static>;

/// What a pool key must be: photo ids, `(photo id, stage)` pairs and the like.
pub trait Key: Hash + Eq + Clone + Send + 'static {}
impl<T: Hash + Eq + Clone + Send + 'static> Key for T {}

/// Threads for image work: one core is left for the UI, and more than six rarely helps because
/// decoding is limited by memory bandwidth and disk reads.
pub fn default_threads() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get().saturating_sub(1))
        .unwrap_or(1)
        .clamp(1, 6)
}

pub struct Pool<K: Key> {
    shared: Arc<Shared<K>>,
    workers: Vec<JoinHandle<()>>,
}

impl<K: Key> Pool<K> {
    pub fn new(threads: usize) -> Self {
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                heap: BinaryHeap::new(),
                queued: HashMap::new(),
                visible: Vec::new(),
                counter: 0,
                running: 0,
                shutdown: false,
            }),
            work: Condvar::new(),
            idle: Condvar::new(),
        });
        let workers = (0..threads.max(1))
            .map(|i| {
                let shared = Arc::clone(&shared);
                std::thread::Builder::new()
                    .name(format!("pixalbum-worker-{i}"))
                    .spawn(move || worker(&shared))
                    .expect("could not start a worker thread")
            })
            .collect();
        Self { shared, workers }
    }

    /// Queues a task. Returns false if the key is already queued; its priority is then raised to
    /// `priority` if that is higher, and the new task is dropped.
    pub fn submit(
        &self,
        key: K,
        group: u32,
        priority: Priority,
        task: impl FnOnce() + Send + 'static,
    ) -> bool {
        let mut st = self.shared.lock();
        if let Some(q) = st.queued.get_mut(&key) {
            if priority > q.base {
                q.base = priority;
            }
            if priority > q.prio {
                q.prio = priority;
                st.push(&key);
            }
            return false;
        }
        let order = st.next();
        st.queued.insert(
            key.clone(),
            Queued {
                task: Box::new(task),
                base: priority,
                prio: priority,
                submit_order: order,
                order,
                generation: 0,
                group,
            },
        );
        st.push(&key);
        drop(st);
        self.shared.work.notify_one();
        true
    }

    /// Marks these keys as on screen: they run next, in the order given. Keys from the previous
    /// call go back to their own priority and place in the queue.
    pub fn set_visible(&self, keys: &[K]) {
        let mut st = self.shared.lock();
        for key in std::mem::take(&mut st.visible) {
            if let Some(q) = st.queued.get_mut(&key) {
                q.prio = q.base;
                q.order = q.submit_order;
                st.push(&key);
            }
        }
        for key in keys {
            let order = st.next();
            if let Some(q) = st.queued.get_mut(key) {
                q.prio = q.base.max(Priority::Visible);
                q.order = order;
                st.push(key);
                st.visible.push(key.clone());
            }
        }
    }

    /// Drops every queued task of a group (a job). Tasks already running finish; they should
    /// check the job's cancel token. Returns how many were dropped.
    pub fn cancel_group(&self, group: u32) -> usize {
        let mut st = self.shared.lock();
        let before = st.queued.len();
        st.queued.retain(|_, q| q.group != group);
        let dropped = before - st.queued.len();
        if st.is_idle() {
            self.shared.idle.notify_all();
        }
        dropped
    }

    pub fn queued(&self) -> usize {
        self.shared.lock().queued.len()
    }

    /// Blocks until nothing is queued or running.
    pub fn wait_idle(&self) {
        let mut st = self.shared.lock();
        while !st.is_idle() {
            st = self
                .shared
                .idle
                .wait(st)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

impl<K: Key> Drop for Pool<K> {
    /// Drops queued work, lets running tasks finish, and joins the threads.
    fn drop(&mut self) {
        self.shared.lock().shutdown = true;
        self.shared.work.notify_all();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

struct Shared<K> {
    state: Mutex<State<K>>,
    work: Condvar,
    idle: Condvar,
}

impl<K> Shared<K> {
    fn lock(&self) -> MutexGuard<'_, State<K>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct State<K> {
    /// May hold stale entries for re-prioritised keys; `generation` tells them apart.
    heap: BinaryHeap<Entry<K>>,
    queued: HashMap<K, Queued>,
    visible: Vec<K>,
    counter: u64,
    running: usize,
    shutdown: bool,
}

impl<K: Key> State<K> {
    fn next(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }

    /// (Re)inserts a queued key into the heap with its current priority and order.
    fn push(&mut self, key: &K) {
        let generation = self.next();
        if let Some(q) = self.queued.get_mut(key) {
            q.generation = generation;
            let entry = Entry {
                prio: q.prio,
                order: q.order,
                generation,
                key: key.clone(),
            };
            self.heap.push(entry);
        }
    }

    fn pop(&mut self) -> Option<Task> {
        while let Some(entry) = self.heap.pop() {
            let current = self
                .queued
                .get(&entry.key)
                .is_some_and(|q| q.generation == entry.generation);
            if current {
                return self.queued.remove(&entry.key).map(|q| q.task);
            }
        }
        None
    }

    fn is_idle(&self) -> bool {
        self.queued.is_empty() && self.running == 0
    }
}

struct Queued {
    task: Task,
    /// The priority it was submitted with; `prio` may be raised above it while visible.
    base: Priority,
    prio: Priority,
    submit_order: u64,
    order: u64,
    generation: u64,
    group: u32,
}

struct Entry<K> {
    prio: Priority,
    order: u64,
    generation: u64,
    key: K,
}

impl<K> Ord for Entry<K> {
    /// Max-heap: higher priority first, then lower order (earlier) first.
    fn cmp(&self, other: &Self) -> Ordering {
        self.prio
            .cmp(&other.prio)
            .then_with(|| other.order.cmp(&self.order))
            .then_with(|| other.generation.cmp(&self.generation))
    }
}

impl<K> PartialOrd for Entry<K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<K> PartialEq for Entry<K> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<K> Eq for Entry<K> {}

fn worker<K: Key>(shared: &Shared<K>) {
    loop {
        let task = {
            let mut st = shared.lock();
            loop {
                if st.shutdown {
                    return;
                }
                if let Some(task) = st.pop() {
                    st.running += 1;
                    break task;
                }
                st = shared.work.wait(st).unwrap_or_else(PoisonError::into_inner);
            }
        };
        // One bad file must not take a worker (or the app) down with it.
        if catch_unwind(AssertUnwindSafe(task)).is_err() {
            tracing::error!("a background task panicked; continuing with the next one");
        }
        let mut st = shared.lock();
        st.running -= 1;
        if st.is_idle() {
            shared.idle.notify_all();
        }
    }
}

#[cfg(test)]
#[path = "pool_tests.rs"]
mod tests;
