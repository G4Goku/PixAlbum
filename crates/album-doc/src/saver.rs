//! Background saving: edits return at once and a worker thread writes the newest state of each
//! album. Writes are coalesced (a state replaced before it was written is skipped), and `flush`
//! waits until everything queued is on disk.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::custom_fonts::keep_used_fonts;
use crate::error::Result;
use crate::history::History;
use crate::model::Album;
use crate::store::AlbumStore;

/// Told after each write: the album id, the revision written, and whether it worked. It runs on
/// the saver thread.
pub type OnSaved = Arc<dyn Fn(&str, u32, &Result<()>) + Send + Sync>;

struct Job {
    store: AlbumStore,
    album: Album,
    history: History,
}

impl Job {
    fn same_album(&self, other: &Job) -> bool {
        self.album.id == other.album.id && self.store.root() == other.store.root()
    }
}

#[derive(Default)]
struct Queue {
    jobs: Vec<Job>,
    busy: bool,
    stop: bool,
}

struct Shared {
    /// The app's own fonts: those a saved album uses are copied into its project.
    fonts: Option<PathBuf>,
    queue: Mutex<Queue>,
    /// Signalled when work arrives, when the worker goes idle and on stop.
    changed: Condvar,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn wait<'a>(&self, guard: MutexGuard<'a, Queue>) -> MutexGuard<'a, Queue> {
        self.changed
            .wait(guard)
            .unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Saver {
    shared: Arc<Shared>,
    worker: Option<JoinHandle<()>>,
}

impl Saver {
    pub fn start(on_saved: OnSaved, fonts: Option<PathBuf>) -> std::io::Result<Self> {
        let shared = Arc::new(Shared {
            fonts,
            queue: Mutex::new(Queue::default()),
            changed: Condvar::new(),
        });
        let worker_shared = Arc::clone(&shared);
        let worker = std::thread::Builder::new()
            .name("album-saver".into())
            .spawn(move || run(&worker_shared, &on_saved))?;
        Ok(Self {
            shared,
            worker: Some(worker),
        })
    }

    /// Queues a state to write, replacing an older unwritten state of the same album.
    pub fn queue(&self, store: &AlbumStore, album: Album, history: History) {
        let job = Job {
            store: store.clone(),
            album,
            history,
        };
        let mut queue = self.shared.lock();
        match queue.jobs.iter_mut().find(|old| old.same_album(&job)) {
            Some(old) => *old = job,
            None => queue.jobs.push(job),
        }
        drop(queue);
        self.shared.changed.notify_all();
    }

    /// Waits until every queued state is written or has failed. Never call it while holding a
    /// lock that `on_saved` takes.
    pub fn flush(&self) {
        let mut queue = self.shared.lock();
        while !queue.jobs.is_empty() || queue.busy {
            queue = self.shared.wait(queue);
        }
    }
}

impl Drop for Saver {
    /// Writes what is still queued, then stops the worker.
    fn drop(&mut self) {
        self.shared.lock().stop = true;
        self.shared.changed.notify_all();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn run(shared: &Shared, on_saved: &OnSaved) {
    loop {
        let jobs = {
            let mut queue = shared.lock();
            while queue.jobs.is_empty() && !queue.stop {
                queue = shared.wait(queue);
            }
            if queue.jobs.is_empty() {
                return;
            }
            queue.busy = true;
            std::mem::take(&mut queue.jobs)
        };
        for job in jobs {
            // A panic must not stop saving or leave `flush` waiting forever.
            let outcome = catch_unwind(AssertUnwindSafe(|| {
                let result = job.store.write(&job.album, &job.history);
                if let Err(err) = &result {
                    tracing::warn!(album = %job.album.id, %err, "could not save the album");
                }
                if let Some(fonts) = &shared.fonts {
                    keep_used_fonts(job.store.root(), fonts, &job.album);
                }
                on_saved(&job.album.id, job.album.revision, &result);
            }));
            if outcome.is_err() {
                tracing::error!(album = %job.album.id, "the album saver panicked");
            }
        }
        shared.lock().busy = false;
        shared.changed.notify_all();
    }
}

/// Milliseconds since 1970, as stamped on albums and versions.
pub fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_millis() as f64)
}

#[cfg(test)]
#[path = "saver_tests.rs"]
mod tests;
