//! What Auto Build takes and gives back: its photos and options, the album it made, and the
//! report on it (chapters, each spread's layout and resolution, photos left out).

use album_doc::{Album, MAX_SPREADS, PhotoRef};

use crate::chapters::ChapterPlan;
use crate::score::PhotoInfo;
use crate::style::Density;
use crate::title::Title;

/// A photo to build with.
#[derive(Debug, Clone, PartialEq)]
pub struct BuildPhoto {
    pub photo: PhotoRef,
    /// When it was taken (camera offsets applied).
    pub taken_ms: Option<i64>,
    pub info: PhotoInfo,
}

/// How much an album uses the album designs beside the plain layouts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mix {
    /// Plain layouts only.
    #[default]
    Simple,
    /// Designs and plain layouts take turns.
    Mixed,
    /// A design wherever one suits the photos.
    Creative,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuildOptions {
    /// The pacing; the style's own when None.
    pub density: Option<Density>,
    /// Exactly this many spreads, the title spread included; from the pacing when None.
    pub spreads: Option<usize>,
    /// Picks among equally good layouts: another seed gives a variation.
    pub seed: u64,
    /// A blueprint's chapters, in order; empty for "Chapter 1", "Chapter 2"…
    pub chapters: Vec<ChapterPlan>,
    /// A title spread to open the album with.
    pub title: Option<Title>,
    pub designs: Mix,
    /// Designs with places for words may be used too; their sample words never print.
    pub words: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ChapterInfo {
    pub name: String,
    /// Its first spread's index in the album.
    pub first: usize,
    pub spreads: usize,
    pub photos: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SpreadReport {
    /// The layout's id, or `title` for the title spread.
    pub layout: String,
    pub score: f64,
    /// The lowest print resolution on the spread (infinite without photos).
    pub min_ppi: f64,
    pub faces_cut: usize,
    pub faces_in_gutter: usize,
    /// One photo opening its chapter.
    pub hero: bool,
    /// Laid out with an album design.
    pub design: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftOutWhy {
    /// The spreads asked for hold fewer photos (the lowest-rated stay out).
    NoRoom,
    /// Too few pixels for half the print DPI in any frame.
    TooSmall,
    /// An extra shot of a burst whose best (or picked or starred) shot is in.
    Extra,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeftOut {
    pub photo: u32,
    pub why: LeftOutWhy,
}

/// A photo placed below the preset's DPI (never below half of it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LowPpi {
    /// The spread's index in the album.
    pub spread: usize,
    pub photo: u32,
    pub ppi: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Build {
    /// The base album with the new spreads; ids continue from its `next_id`.
    pub album: Album,
    pub chapters: Vec<ChapterInfo>,
    /// One for each spread, in order.
    pub spreads: Vec<SpreadReport>,
    pub left_out: Vec<LeftOut>,
    pub low_ppi: Vec<LowPpi>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BuildError {
    #[error("Choose some photos to build the album from.")]
    NoPhotos,
    #[error("Ask for 1 to {MAX_SPREADS} spreads (2 or more with a title spread).")]
    Spreads,
    #[error("No layout of this style fits the album's print size.")]
    NoLayouts,
    #[error("None of these photos has enough pixels to print at this size.")]
    TooSmall,
    #[error("{photos} photos fill at most {most} spreads: ask for fewer.")]
    TooFewPhotos { photos: usize, most: usize },
}
