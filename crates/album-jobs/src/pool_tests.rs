use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use super::*;

/// A one-thread pool whose worker is held by a gate task, so the test can queue work and then
/// watch the order it runs in.
struct Gated {
    pool: Pool<u32>,
    release: mpsc::Sender<()>,
    ran: Arc<Mutex<Vec<u32>>>,
}

impl Gated {
    fn new() -> Self {
        let pool = Pool::new(1);
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel::<()>();
        pool.submit(0, 0, Priority::Interactive, move || {
            started_tx.send(()).unwrap();
            release_rx.recv().unwrap();
        });
        started_rx.recv().unwrap();
        Self {
            pool,
            release: release_tx,
            ran: Arc::default(),
        }
    }

    fn add(&self, key: u32, group: u32, priority: Priority) -> bool {
        let ran = Arc::clone(&self.ran);
        self.pool.submit(key, group, priority, move || {
            ran.lock().unwrap().push(key);
        })
    }

    fn run(self) -> Vec<u32> {
        self.release.send(()).unwrap();
        self.pool.wait_idle();
        self.ran.lock().unwrap().clone()
    }
}

#[test]
fn runs_higher_priority_first_then_in_submit_order() {
    let g = Gated::new();
    g.add(1, 0, Priority::Background);
    g.add(2, 0, Priority::Thumbnail);
    g.add(3, 0, Priority::Interactive);
    g.add(4, 0, Priority::Thumbnail);
    assert_eq!(g.run(), [3, 2, 4, 1]);
}

#[test]
fn visible_keys_jump_the_queue_and_fall_back_when_replaced() {
    let g = Gated::new();
    for key in 1..=5 {
        g.add(key, 0, Priority::Thumbnail);
    }
    g.pool.set_visible(&[4, 2]);
    g.pool.set_visible(&[5, 9]); // 9 is not queued: ignored
    assert_eq!(g.run(), [5, 1, 2, 3, 4]);

    let g = Gated::new();
    for key in 1..=5 {
        g.add(key, 0, Priority::Thumbnail);
    }
    g.pool.set_visible(&[4, 2]);
    assert_eq!(g.run(), [4, 2, 1, 3, 5]);
}

#[test]
fn a_key_is_queued_once_and_keeps_the_higher_priority() {
    let g = Gated::new();
    assert!(g.add(1, 0, Priority::Background));
    assert!(g.add(2, 0, Priority::Thumbnail));
    assert!(!g.add(1, 0, Priority::Interactive));
    assert_eq!(g.pool.queued(), 2);
    assert_eq!(g.run(), [1, 2]);
}

#[test]
fn cancelling_a_group_drops_only_its_queued_tasks() {
    let g = Gated::new();
    g.add(1, 7, Priority::Thumbnail);
    g.add(2, 8, Priority::Thumbnail);
    g.add(3, 7, Priority::Background);
    assert_eq!(g.pool.cancel_group(7), 2);
    assert_eq!(g.run(), [2]);
}

#[test]
fn a_panicking_task_does_not_stop_the_pool() {
    let pool: Pool<u32> = Pool::new(1);
    let ran = Arc::new(Mutex::new(false));
    pool.submit(1, 0, Priority::Thumbnail, || panic!("bad file"));
    let flag = Arc::clone(&ran);
    pool.submit(2, 0, Priority::Background, move || {
        *flag.lock().unwrap() = true;
    });
    pool.wait_idle();
    assert!(*ran.lock().unwrap());
}

#[test]
fn many_threads_run_everything_once() {
    let pool: Pool<u32> = Pool::new(4);
    let count = Arc::new(Mutex::new(0));
    for key in 0..500 {
        let count = Arc::clone(&count);
        pool.submit(key, 0, Priority::Thumbnail, move || {
            *count.lock().unwrap() += 1;
        });
    }
    pool.wait_idle();
    assert_eq!(*count.lock().unwrap(), 500);
    assert!(default_threads() >= 1 && default_threads() <= 6);
}
