//! Events Rust sends to the UI. Each one is registered in `specta_builder` and typed in the bindings.

use album_jobs::JobProgress;
use serde::Serialize;
use specta::Type;
use tauri_specta::Event;

/// A job started, moved on, or ended. Throttled to about 10 a second per job.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct JobProgressEvent(pub JobProgress);
