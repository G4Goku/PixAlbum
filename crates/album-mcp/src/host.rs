//! What the tools need from the running app.

use std::path::PathBuf;

use album_catalog::MarkSet;
use album_jobs::JobProgress;

/// The project open in the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenProject {
    pub name: String,
    /// Its `catalog.sqlite`; the tools read it on their own connection.
    pub catalog: PathBuf,
}

/// What a mark or an undo did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marked {
    /// How many photos' marks changed.
    pub changed: u32,
    /// "Rated 3 photos 4 stars", "Undone: Picked 1 photo".
    pub message: String,
}

/// The app, as the tools see it. Methods are called on a blocking thread; errors are messages
/// for the user.
pub trait Host: Send + Sync + 'static {
    fn project(&self) -> Option<OpenProject>;

    /// Background jobs: running ones and the last few finished.
    fn jobs(&self) -> Vec<JobProgress>;

    /// Marks photos the way the app's keys do: one undo step, XMP sidecars when that setting is
    /// on, and the Library updated.
    fn mark(&self, ids: &[i64], set: &MarkSet) -> Result<Marked, String>;

    /// Undoes the last change to marks, made here or in the app.
    fn undo(&self) -> Result<Marked, String>;
}
