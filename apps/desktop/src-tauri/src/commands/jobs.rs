//! Background job commands: list for the status bar, and cancel.

use album_jobs::JobProgress;
use tauri::State;

use crate::state::AppState;

/// Running jobs and the most recent finished ones, oldest first.
#[tauri::command]
pub fn jobs_list(state: State<'_, AppState>) -> Vec<JobProgress> {
    state.jobs().list()
}

/// Asks a running job to stop. Returns false if it had already ended.
#[tauri::command]
pub fn job_cancel(state: State<'_, AppState>, id: u32) -> bool {
    state.jobs().cancel(id)
}
