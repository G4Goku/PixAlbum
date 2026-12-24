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

/// An album of the open project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlbumBrief {
    pub id: String,
    pub name: String,
    pub spreads: u32,
    /// Open on the app's Design page.
    pub open: bool,
}

/// One preflight issue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Errors stop an export; warnings do not.
    pub error: bool,
    /// Spread number from 1; None for the whole album.
    pub spread: Option<u32>,
    pub photo: Option<i64>,
    /// A few words: "152 ppi < 300 dpi".
    pub problem: String,
}

/// What a preflight found, with the export settings it checked against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// "300 dpi, JPEG 95, sRGB".
    pub settings: String,
    pub findings: Vec<Finding>,
}

/// An export the app started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Started {
    pub job: u32,
    /// Where the files go.
    pub folder: String,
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

    /// The project's albums, in the order the app lists them.
    fn albums(&self) -> Result<Vec<AlbumBrief>, String>;

    /// Checks an album against its saved export settings. `spreads` are spread numbers from 1;
    /// empty means all.
    fn preflight(&self, album: &str, spreads: &[u32]) -> Result<Checked, String>;

    /// Starts exporting an album with its saved settings, without changing them. `dest`
    /// overrides the default folder.
    fn export(&self, album: &str, spreads: &[u32], dest: Option<&str>) -> Result<Started, String>;
}
