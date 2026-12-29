//! What the tools need from the running app.

use std::path::PathBuf;
use std::sync::Arc;

use album_catalog::{Catalog, MarkSet};
use album_doc::{Album, CustomFonts, Edit, Looks, NewAlbum, Preset};
use album_jobs::JobProgress;
use album_library::{LayoutSpec, SpreadColors};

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

/// A client's open comment on an album (Step 11), for `view`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// The spread's number from 1; 0 for the cover.
    pub spread: u32,
    /// The photo under the comment's pin.
    pub photo: Option<u32>,
    pub text: String,
    /// The spread changed since the proof the client saw.
    pub changed: bool,
}

/// Where the client stands on a page (Step 11.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageMark {
    Approved,
    Changes,
    /// Changed since the proof the client saw.
    Changed,
    /// In a proof, not answered yet.
    Waiting,
    /// In no proof yet.
    New,
}

/// The client's side of an album, for `view`: empty until a proof was made.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientNotes {
    /// The latest proof's number; 0 when there is none.
    pub proof: u32,
    /// Each page by number from 1, the cover as 0.
    pub pages: Vec<(u32, PageMark)>,
    /// The album's approval: on which proof, and whether it changed since.
    pub album: Option<(u32, bool)>,
    /// The open comments.
    pub notes: Vec<Note>,
}

/// A client proof the app started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProofStarted {
    pub job: u32,
    pub round: u32,
    /// The folder the proof goes in.
    pub folder: String,
}

/// Edits worked out for an album, and the undo step's name.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    pub edits: Vec<Edit>,
    pub label: String,
}

/// An album after a change Claude made.
#[derive(Debug, Clone, PartialEq)]
pub struct Changed {
    pub album: Album,
    /// What the change did ("Swapped two photos", "Undone: Built the album"); `None` when it
    /// changed nothing.
    pub message: Option<String>,
    /// The app opened the album to make the change.
    pub opened: bool,
}

/// What a contact sheet shows.
#[derive(Debug, Clone, PartialEq)]
pub enum SheetOf {
    /// Spreads of an album, by index from 0: each photo tagged with its id, text boxes, empty
    /// frames and soft photos too; an overview draws them smaller, numbers only.
    Spreads {
        album: Box<Album>,
        spreads: Vec<usize>,
        overview: bool,
    },
    /// Photos by id and fingerprint, in a grid.
    Photos(Vec<(u32, String)>),
}

/// A contact sheet: one JPEG holding the first `shown` of the items asked for. `missing` photos
/// had no cached preview yet (they are queued to be made) and are left out of the picture;
/// `soft` frames print below 2/3 of the DPI (preflight warns) and are tagged red with their PPI.
#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    pub jpeg: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub shown: usize,
    pub missing: usize,
    pub soft: usize,
}

/// Works out a change from the album as it is, the project's catalog and the saved layouts.
pub type Work<'a> = dyn FnMut(&Album, &Catalog, &[LayoutSpec]) -> Result<Change, String> + 'a;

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

    /// Starts making the album's next client proof (Step 11).
    fn proof(&self, album: &str) -> Result<ProofStarted, String>;

    /// Imports a comments file a client saved from a proof; replies with a summary line.
    fn import_comments(&self, album: &str, path: &str) -> Result<String, String>;

    /// The client's answers on an album: approvals and open comments.
    fn client(&self, _album: &str) -> ClientNotes {
        ClientNotes::default()
    }

    /// An album as it is now: the open one's live state, another's saved file.
    fn album(&self, id: &str) -> Result<Album, String>;

    /// Print sizes: the built-in ones and the user's own.
    fn presets(&self) -> Vec<Preset>;

    /// The user's saved layouts, as the Layouts panel lists them.
    fn saved_layouts(&self) -> Vec<LayoutSpec>;

    /// The looks photos can take: the built-ins and the open project's own.
    fn looks(&self) -> Looks {
        Looks::builtin()
    }

    /// The fonts text can take: the bundled ones and the user's own.
    fn fonts(&self) -> CustomFonts {
        CustomFonts::bundled()
    }

    /// Colours of spreads' photos, for album designs.
    fn colors(&self) -> Arc<SpreadColors>;

    /// Makes an album and opens it in the app; returns its id.
    fn create(&self, spec: NewAlbum) -> Result<String, String>;

    /// Opens the album in the app when another is open (saving that one first), works out a
    /// change with `work` and applies it as one undo step, which the app shows at once.
    fn change(&self, id: &str, work: &mut Work<'_>) -> Result<Changed, String>;

    /// Undoes (or redoes) the album's last change, made here or in the app.
    fn undo_album(&self, id: &str, redo: bool) -> Result<Changed, String>;

    /// Draws a contact sheet `width` px wide (512–1568) from the cached previews, as many of the
    /// items as fit within what Claude reads unscaled.
    fn sheet(&self, of: &SheetOf, width: u32) -> Result<Sheet, String>;
}
