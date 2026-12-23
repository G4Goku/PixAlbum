//! What the app keeps between commands: the open project, the recent list, background jobs.

use std::sync::{Mutex, MutexGuard, PoisonError};

use album_catalog::{Project, RecentList};
use album_jobs::Jobs;

pub struct AppState {
    project: Mutex<Option<Project>>,
    recent: Mutex<RecentList>,
    jobs: Jobs,
}

impl AppState {
    pub fn new(recent: RecentList, jobs: Jobs) -> Self {
        Self {
            project: Mutex::new(None),
            recent: Mutex::new(recent),
            jobs,
        }
    }

    /// The open project, if any. A panic in another command must not lock the user out, so a
    /// poisoned lock is taken over rather than propagated.
    pub fn project(&self) -> MutexGuard<'_, Option<Project>> {
        self.project.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn recent(&self) -> MutexGuard<'_, RecentList> {
        self.recent.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn jobs(&self) -> &Jobs {
        &self.jobs
    }
}
