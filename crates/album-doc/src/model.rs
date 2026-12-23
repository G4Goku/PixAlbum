//! The album document: an album is a preset plus an ordered list of spreads, each with a
//! background and elements. Geometry is in millimetres from the top-left of the spread's trim
//! box. Ids are numbers from the album's `next_id`, unique within the album.
//!
//! Adding an optional field (with `#[serde(default)]`) needs no new schema version; renaming,
//! removing or changing the meaning of one does (see `migrate.rs`).

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::{DocError, Result};
use crate::preset::Preset;

/// The album format this version writes. Older files are migrated when read.
pub const SCHEMA_VERSION: u32 = 1;
/// The background of new spreads.
pub const DEFAULT_BACKGROUND: &str = "#FFFFFF";
/// Most spreads an album can have.
pub const MAX_SPREADS: usize = 500;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Album {
    pub schema: u32,
    pub id: String,
    pub name: String,
    /// Event type id from the catalog (`"wedding-kerala"`), or `"other"`.
    pub event: String,
    /// Style family id (`"minimal-classic"`); styles shape templates from Step 7.
    pub style: String,
    /// A full copy, so editing or deleting a preset never moves a designed album.
    pub preset: Preset,
    pub spreads: Vec<Spread>,
    /// The id the next spread or element gets.
    pub next_id: u32,
    /// Counts changes; the saved undo history records the revision it belongs to.
    pub revision: u32,
    pub created_ms: f64,
    pub modified_ms: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Spread {
    pub id: u32,
    pub background: Background,
    #[serde(default)]
    pub elements: Vec<Element>,
    /// The template it was laid out from (Step 7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// The story chapter it belongs to (Step 7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Background {
    /// A flat colour, `#RRGGBB`.
    Color { color: String },
}

impl Default for Background {
    fn default() -> Self {
        Self::Color {
            color: DEFAULT_BACKGROUND.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Element {
    Photo(PhotoFrame),
    Text(TextBox),
    Shape(Shape),
}

impl Element {
    pub fn id(&self) -> u32 {
        match self {
            Self::Photo(e) => e.id,
            Self::Text(e) => e.id,
            Self::Shape(e) => e.id,
        }
    }

    pub(crate) fn set_id(&mut self, id: u32) {
        match self {
            Self::Photo(e) => e.id = id,
            Self::Text(e) => e.id = id,
            Self::Shape(e) => e.id = id,
        }
    }
}

/// A rectangle in millimetres, from the top-left of the spread's trim box.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PhotoFrame {
    pub id: u32,
    pub rect: Rect,
    /// Degrees, clockwise.
    #[serde(default)]
    pub rotation: f64,
    /// Empty frames are placeholders.
    #[serde(default)]
    pub photo: Option<PhotoRef>,
    #[serde(default)]
    pub crop: Crop,
    #[serde(default)]
    pub border: Option<Stroke>,
    #[serde(default)]
    pub radius_mm: f64,
    #[serde(default = "opaque")]
    pub opacity: f64,
}

/// A catalog photo: its id in this project and its fingerprint, so it can be found again if the
/// catalog is rebuilt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhotoRef {
    pub id: u32,
    pub fp: String,
}

/// Which part of the upright photo shows: the centre (0–1 across and down) and the zoom
/// (1 = just fills the frame).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct Crop {
    pub cx: f64,
    pub cy: f64,
    pub zoom: f64,
}

impl Default for Crop {
    fn default() -> Self {
        Self {
            cx: 0.5,
            cy: 0.5,
            zoom: 1.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Stroke {
    pub width_mm: f64,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TextBox {
    pub id: u32,
    pub rect: Rect,
    #[serde(default)]
    pub rotation: f64,
    pub text: String,
    pub font: String,
    pub size_pt: f64,
    pub color: String,
    #[serde(default)]
    pub align: TextAlign,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Shape {
    pub id: u32,
    pub rect: Rect,
    #[serde(default)]
    pub rotation: f64,
    pub shape: ShapeKind,
    #[serde(default)]
    pub fill: Option<String>,
    #[serde(default)]
    pub stroke: Option<Stroke>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ShapeKind {
    Rectangle,
    Ellipse,
    Line,
}

fn opaque() -> f64 {
    1.0
}

impl Spread {
    pub fn blank(id: u32) -> Self {
        Self {
            id,
            background: Background::default(),
            elements: Vec::new(),
            template: None,
            chapter: None,
        }
    }
}

/// What a new album starts from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NewAlbum {
    pub name: String,
    pub event: String,
    pub style: String,
    pub preset: Preset,
    pub spreads: u32,
}

impl Album {
    /// A new album with `spec.spreads` blank spreads.
    pub fn new(id: String, spec: NewAlbum, now_ms: f64) -> Result<Self> {
        let name = spec.name.trim().to_string();
        if name.is_empty() {
            return Err(DocError::Invalid("Give the album a name.".into()));
        }
        let count = spec.spreads as usize;
        if count == 0 || count > MAX_SPREADS {
            return Err(DocError::Invalid(format!(
                "An album has 1 to {MAX_SPREADS} spreads."
            )));
        }
        spec.preset.check()?;
        let spreads: Vec<Spread> = (1..=spec.spreads).map(Spread::blank).collect();
        Ok(Self {
            schema: SCHEMA_VERSION,
            id,
            name,
            event: spec.event,
            style: spec.style,
            preset: spec.preset,
            next_id: spec.spreads + 1,
            spreads,
            revision: 0,
            created_ms: now_ms,
            modified_ms: now_ms,
        })
    }

    /// Hands out a fresh id.
    pub fn take_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// The position of the spread with this id.
    pub fn spread_index(&self, id: u32) -> Option<usize> {
        self.spreads.iter().position(|s| s.id == id)
    }

    /// Checks what a reader relies on: a valid preset, unique ids below `next_id`, a sane size.
    pub fn check(&self) -> Result<()> {
        self.preset.check().map_err(DocError::damaged)?;
        if self.spreads.len() > MAX_SPREADS {
            return Err(DocError::damaged(format!(
                "{} spreads (at most {MAX_SPREADS})",
                self.spreads.len()
            )));
        }
        let mut seen = HashSet::new();
        let ids = self
            .spreads
            .iter()
            .flat_map(|s| std::iter::once(s.id).chain(s.elements.iter().map(Element::id)));
        for id in ids {
            if id == 0 || id >= self.next_id || !seen.insert(id) {
                return Err(DocError::damaged(format!(
                    "id {id} is repeated or out of range"
                )));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "model_tests.rs"]
mod tests;
