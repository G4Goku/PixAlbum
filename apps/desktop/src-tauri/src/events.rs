//! Events Rust sends to the UI. Each one is registered in `specta_builder` and typed in the bindings.

use album_jobs::JobProgress;
use serde::Serialize;
use specta::Type;
use tauri_specta::Event;

use crate::commands::albums::AlbumView;

/// A job started, moved on, or ended. Throttled to about 10 a second per job.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct JobProgressEvent(pub JobProgress);

/// The project's photo list changed: photos were added, their times moved, or files went missing
/// or were found. `project` is its folder path, so the UI can ignore a late event from a project
/// it has already closed.
#[derive(Debug, Clone, Serialize, Type, Event)]
#[serde(rename_all = "camelCase")]
pub struct LibraryChangedEvent {
    pub project: String,
    pub photo_count: u32,
}

/// How many of the project's photos cannot be found, after a file check or a relink.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct FilesCheckedEvent {
    pub project: String,
    pub missing: u32,
}

/// Previews and thumbnails of these photos are ready: the UI can swap in the real images.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct PreviewsReadyEvent {
    pub project: String,
    pub ids: Vec<u32>,
}

/// The photo checks changed: new photos were checked, or their verdicts moved (the shoot's
/// middle, bursts after a camera time shift). `analysed` is how many photos are checked.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct AnalysisChangedEvent {
    pub project: String,
    pub analysed: u32,
}

/// Marks of these photos changed (from the app, MCP, undo or redo), as columns like
/// `PhotoColumns`: index `i` of each vector is one photo.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct MarksChangedEvent {
    pub project: String,
    pub ids: Vec<u32>,
    pub rating: Vec<u8>,
    pub flag: Vec<i8>,
    /// 0 none, 1 red … 5 purple.
    pub label: Vec<u8>,
    /// Set when Claude Code made the change, so the UI can say so and update Undo and Redo,
    /// which it otherwise learns from its own calls.
    pub note: Option<MarkNote>,
}

#[derive(Debug, Clone, Serialize, Type)]
pub struct MarkNote {
    /// "Picked 12 photos", "Undone: Picked 12 photos".
    pub message: String,
    pub undo: Option<String>,
    pub redo: Option<String>,
}

/// Some XMP sidecars could not be written (only when write-back is on). The marks are saved in
/// the project either way.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct SidecarProblemEvent {
    pub failed: u32,
    /// Why the first one failed, with its path.
    pub message: String,
}

/// The saver wrote an album, or could not. The UI shows "Saved" once `revision` is the one it
/// shows; `problem` explains a failed write (the next change tries again).
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct AlbumSavedEvent {
    pub id: String,
    pub revision: u32,
    pub problem: Option<String>,
}

/// Claude Code changed an album: the UI swaps in `view` (Undo and Redo included) and says what
/// it did. `opened` is set when the app opened that album for the change, closing another.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct AlbumChangedEvent {
    pub project: String,
    pub view: AlbumView,
    pub opened: bool,
}

/// Claude Code imported a client's comments: the UI reloads them when `album` is open.
#[derive(Debug, Clone, Serialize, Type, Event)]
pub struct CommentsImportedEvent {
    pub album: String,
    pub summary: String,
}
