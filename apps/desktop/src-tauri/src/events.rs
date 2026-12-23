//! Events Rust sends to the UI. Each one is registered in `specta_builder` and typed in the bindings.

use album_jobs::JobProgress;
use serde::Serialize;
use specta::Type;
use tauri_specta::Event;

/// A job started, moved on, or ended. Throttled to about 10 a second per job.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct JobProgressEvent(pub JobProgress);

/// Photos were added to a project. `project` is its folder path, so the UI can ignore a late
/// event from a project it has already closed.
#[derive(Debug, Clone, Serialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct LibraryChangedEvent {
    pub project: String,
    pub photo_count: u32,
}

/// Previews and thumbnails of these photos are ready: the UI can swap in the real images.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct PreviewsReadyEvent {
    pub project: String,
    pub ids: Vec<u32>,
}
