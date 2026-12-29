//! User-visible jobs (import, previews, relink): progress that the UI and MCP clients can show.
//! Progress reports are throttled to 10 a second; the start and the end are always reported.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use serde::Serialize;
use specta::Type;

use crate::cancel::CancelToken;

const MIN_INTERVAL_MS: u64 = 100;
const NEVER: u64 = u64::MAX;
/// Finished jobs kept for the status bar and MCP `status`.
const KEEP_FINISHED: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum JobKind {
    Import,
    Previews,
    Relink,
    Export,
    // Checking photos for sharpness, exposure, noise and bursts (Step 8A).
    Analysis,
    // Making a client proof (Step 11).
    Proof,
    // Making a social carousel (Step 11.5).
    Carousel,
    // Making a contact-sheet PDF (Step 11.6).
    ContactSheet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Running,
    Done,
    Cancelled,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct JobProgress {
    pub id: u32,
    pub kind: JobKind,
    pub state: JobState,
    pub done: u32,
    pub total: u32,
    /// What the job is doing, or its summary once finished ("2,031 added, 12 already in").
    pub message: String,
}

type Sink = Arc<dyn Fn(&JobProgress) + Send + Sync>;

/// Starts jobs and remembers recent ones. Cheap to clone.
#[derive(Clone)]
pub struct Jobs {
    next_id: Arc<AtomicU32>,
    jobs: Arc<Mutex<Vec<Arc<JobInner>>>>,
    sink: Sink,
}

impl Jobs {
    /// `sink` receives every progress report, e.g. to forward it to the UI as an event.
    pub fn new(sink: impl Fn(&JobProgress) + Send + Sync + 'static) -> Self {
        Self {
            next_id: Arc::new(AtomicU32::new(1)),
            jobs: Arc::default(),
            sink: Arc::new(sink),
        }
    }

    pub fn start(&self, kind: JobKind, total: u32, message: impl Into<String>) -> JobHandle {
        self.start_inner(kind, total, message.into(), false)
            .expect("a non-exclusive start always succeeds")
    }

    /// Starts a job unless one of the same kind is running (checked atomically). Returns None
    /// if one is.
    pub fn try_start(
        &self,
        kind: JobKind,
        total: u32,
        message: impl Into<String>,
    ) -> Option<JobHandle> {
        self.start_inner(kind, total, message.into(), true)
    }

    fn start_inner(
        &self,
        kind: JobKind,
        total: u32,
        message: String,
        exclusive: bool,
    ) -> Option<JobHandle> {
        let mut jobs = lock(&self.jobs);
        let busy = || {
            jobs.iter()
                .any(|j| j.kind == kind && lock(&j.status).0 == JobState::Running)
        };
        if exclusive && busy() {
            return None;
        }
        let job = Arc::new(JobInner {
            id: self.next_id.fetch_add(1, Ordering::Relaxed),
            kind,
            started: Instant::now(),
            done: AtomicU32::new(0),
            total: AtomicU32::new(total),
            status: Mutex::new((JobState::Running, message)),
            last_emit_ms: AtomicU64::new(NEVER),
            emit_lock: Mutex::new(()),
            cancel: CancelToken::new(),
        });
        jobs.push(Arc::clone(&job));
        prune(&mut jobs);
        drop(jobs);
        let handle = JobHandle {
            job,
            sink: Arc::clone(&self.sink),
        };
        handle.emit(true);
        Some(handle)
    }

    /// Asks every running job to stop, e.g. when the project closes.
    pub fn cancel_all(&self) {
        for job in lock(&self.jobs).iter() {
            job.cancel.cancel();
        }
    }

    /// Running jobs and the most recent finished ones, oldest first.
    pub fn list(&self) -> Vec<JobProgress> {
        lock(&self.jobs).iter().map(|j| j.snapshot()).collect()
    }

    /// Asks a running job to stop. Returns false if there is no such running job.
    pub fn cancel(&self, id: u32) -> bool {
        let jobs = lock(&self.jobs);
        let Some(job) = jobs.iter().find(|j| j.id == id) else {
            return false;
        };
        if lock(&job.status).0 != JobState::Running {
            return false;
        }
        job.cancel.cancel();
        true
    }
}

/// The worker's side of a job. Share it with `Arc` across threads. Dropping it before
/// [`finish`](Self::finish) or [`fail`](Self::fail) reports the job as failed.
pub struct JobHandle {
    job: Arc<JobInner>,
    sink: Sink,
}

impl JobHandle {
    pub fn id(&self) -> u32 {
        self.job.id
    }

    /// A token for tasks queued in a [`Pool`](crate::Pool) on behalf of this job.
    pub fn cancel_token(&self) -> CancelToken {
        self.job.cancel.clone()
    }

    pub fn is_cancelled(&self) -> bool {
        self.job.cancel.is_cancelled()
    }

    pub fn advance(&self, n: u32) {
        self.job.done.fetch_add(n, Ordering::Relaxed);
        self.emit(false);
    }

    pub fn set_total(&self, total: u32) {
        self.job.total.store(total, Ordering::Relaxed);
        self.emit(false);
    }

    pub fn set_message(&self, message: impl Into<String>) {
        lock(&self.job.status).1 = message.into();
        self.emit(false);
    }

    /// Ends the job with a summary. A job whose token was cancelled ends as cancelled.
    pub fn finish(&self, summary: impl Into<String>) {
        let state = if self.is_cancelled() {
            JobState::Cancelled
        } else {
            JobState::Done
        };
        self.end(state, summary.into());
    }

    pub fn fail(&self, message: impl Into<String>) {
        self.end(JobState::Failed, message.into());
    }

    pub fn snapshot(&self) -> JobProgress {
        self.job.snapshot()
    }

    fn end(&self, state: JobState, message: String) {
        {
            let mut status = lock(&self.job.status);
            if status.0 != JobState::Running {
                return;
            }
            *status = (state, message);
        }
        tracing::info!(id = self.job.id, kind = ?self.job.kind, ?state, "job ended");
        self.emit(true);
    }

    fn emit(&self, force: bool) {
        // Reports go out under one lock, so the UI never sees "running" after "done".
        let _order = lock(&self.job.emit_lock);
        let snapshot = self.job.snapshot();
        if !force {
            if snapshot.state != JobState::Running {
                return;
            }
            let now = self.job.started.elapsed().as_millis() as u64;
            let last = self.job.last_emit_ms.load(Ordering::Relaxed);
            if last != NEVER && now < last + MIN_INTERVAL_MS {
                return;
            }
        }
        let now = self.job.started.elapsed().as_millis() as u64;
        self.job.last_emit_ms.store(now, Ordering::Relaxed);
        (self.sink)(&snapshot);
    }
}

impl Drop for JobHandle {
    fn drop(&mut self) {
        if lock(&self.job.status).0 == JobState::Running {
            self.fail("Stopped unexpectedly. Details are in the log file.");
        }
    }
}

struct JobInner {
    id: u32,
    kind: JobKind,
    started: Instant,
    done: AtomicU32,
    total: AtomicU32,
    status: Mutex<(JobState, String)>,
    /// Milliseconds after `started` of the last report, or `NEVER`.
    last_emit_ms: AtomicU64,
    emit_lock: Mutex<()>,
    cancel: CancelToken,
}

impl JobInner {
    fn snapshot(&self) -> JobProgress {
        let (state, message) = lock(&self.status).clone();
        JobProgress {
            id: self.id,
            kind: self.kind,
            state,
            done: self.done.load(Ordering::Relaxed),
            total: self.total.load(Ordering::Relaxed),
            message,
        }
    }
}

/// Keeps every running job and the newest `KEEP_FINISHED` finished ones.
fn prune(jobs: &mut Vec<Arc<JobInner>>) {
    let finished = jobs
        .iter()
        .filter(|j| lock(&j.status).0 != JobState::Running)
        .count();
    let mut excess = finished.saturating_sub(KEEP_FINISHED);
    jobs.retain(|j| {
        if excess > 0 && lock(&j.status).0 != JobState::Running {
            excess -= 1;
            false
        } else {
            true
        }
    });
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recorder() -> (Jobs, Arc<Mutex<Vec<JobProgress>>>) {
        let seen: Arc<Mutex<Vec<JobProgress>>> = Arc::default();
        let sink = Arc::clone(&seen);
        let jobs = Jobs::new(move |p| sink.lock().unwrap().push(p.clone()));
        (jobs, seen)
    }

    #[test]
    fn throttles_progress_but_always_reports_start_and_end() {
        let (jobs, seen) = recorder();
        let job = jobs.start(JobKind::Import, 1000, "Reading photos");
        for _ in 0..1000 {
            job.advance(1);
        }
        job.finish("1000 added");
        let seen = seen.lock().unwrap();
        assert!(seen.len() < 20, "{} reports", seen.len());
        assert_eq!(seen[0].state, JobState::Running);
        assert_eq!(seen[0].done, 0);
        let last = seen.last().unwrap();
        assert_eq!(
            (last.state, last.done, last.total),
            (JobState::Done, 1000, 1000)
        );
        assert_eq!(last.message, "1000 added");
    }

    #[test]
    fn a_cancelled_job_ends_as_cancelled() {
        let (jobs, seen) = recorder();
        let job = jobs.start(JobKind::Previews, 10, "Making previews");
        assert!(jobs.cancel(job.id()));
        assert!(job.cancel_token().is_cancelled());
        job.finish("Stopped");
        assert!(!jobs.cancel(job.id()), "already finished");
        assert_eq!(
            seen.lock().unwrap().last().unwrap().state,
            JobState::Cancelled
        );
        assert_eq!(jobs.list()[0].state, JobState::Cancelled);
    }

    #[test]
    fn exclusive_start_waits_for_the_running_job_of_that_kind() {
        let (jobs, _) = recorder();
        let import = jobs.try_start(JobKind::Import, 0, "Importing").unwrap();
        assert!(jobs.try_start(JobKind::Import, 0, "Again").is_none());
        let previews = jobs.try_start(JobKind::Previews, 0, "Previews").unwrap();
        jobs.cancel_all();
        assert!(import.is_cancelled() && previews.is_cancelled());
        import.finish("Stopped");
        assert!(jobs.try_start(JobKind::Import, 0, "Again").is_some());
        previews.finish("Stopped");
    }

    #[test]
    fn dropping_an_unfinished_job_reports_it_failed() {
        let (jobs, seen) = recorder();
        drop(jobs.start(JobKind::Relink, 0, "Looking for missing photos"));
        assert_eq!(seen.lock().unwrap().last().unwrap().state, JobState::Failed);
        assert!(!jobs.cancel(99));
    }

    #[test]
    fn keeps_running_jobs_and_the_newest_finished_ones() {
        let (jobs, _) = recorder();
        let running = jobs.start(JobKind::Import, 0, "Long import");
        for _ in 0..30 {
            jobs.start(JobKind::Previews, 0, "").finish("ok");
        }
        jobs.start(JobKind::Previews, 0, "").finish("ok"); // triggers a prune
        let list = jobs.list();
        assert!(list.iter().any(|j| j.id == running.id()));
        assert!(list.len() <= KEEP_FINISHED + 2);
        running.finish("done");
    }
}
