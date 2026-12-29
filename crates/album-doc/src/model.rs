//! The album document: an album is a preset plus an ordered list of spreads, each with a
//! background and elements. Geometry is in millimetres from the top-left of the spread's trim
//! box. Ids are numbers from the album's `next_id`, unique within the album.
//!
//! Adding an optional field (with `#[serde(default)]`) needs no new schema version; renaming,
//! removing or changing the meaning of one does (see `migrate.rs`).

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::cover::Cover;
pub use crate::element::{
    Crop, Element, PhotoFrame, PhotoRef, Rect, Shadow, Shape, ShapeKind, Stroke, TextAlign, TextBox,
};
use crate::element::{check_color, within};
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
    /// The photo-wrap cover, if the album has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<Cover>,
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
    /// What an album design placed here beside the photos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design: Option<DesignMark>,
}

/// What an album design gave a spread, so the next layout can take it away again. Ids of
/// elements deleted since then may still be listed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DesignMark {
    /// Its colour blocks, line boxes and words.
    #[serde(default)]
    pub placed: Vec<u32>,
    /// Photo frames it turned black and white.
    #[serde(default)]
    pub mono: Vec<u32>,
    /// Photo frames it gave an edge or round corners.
    #[serde(default)]
    pub edged: Vec<u32>,
    #[serde(default)]
    pub page: Option<PageMark>,
}

/// A page colour an album design set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PageMark {
    pub before: Background,
    pub set: Background,
}

impl DesignMark {
    fn renumber(&mut self, ids: &HashMap<u32, u32>) {
        for list in [&mut self.placed, &mut self.mono, &mut self.edged] {
            *list = list.iter().filter_map(|id| ids.get(id).copied()).collect();
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Background {
    /// A flat colour, `#RRGGBB`.
    Color { color: String },
    /// From one colour to another. `angle` is the direction it runs toward, in degrees, as in
    /// CSS: 90 runs left to right, 180 top to bottom.
    Gradient {
        from: String,
        to: String,
        angle: f64,
    },
    /// A photo filling the bleed box over a flat colour; `opacity` fades it toward the colour.
    Image {
        photo: PhotoRef,
        crop: Crop,
        opacity: f64,
        color: String,
    },
    /// A procedural texture (no image files): `ink` marks on `color`, at `scale` (1 = natural).
    Texture {
        texture: Texture,
        color: String,
        ink: String,
        scale: f64,
    },
}

/// Textures drawn by shaders in `assets/shaders/`, the same code in the editor and export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Texture {
    Paper,
    Linen,
    Canvas,
    Speckle,
}

impl Background {
    /// Rejects colours that are not `#RRGGBB` and numbers out of range.
    pub fn check(&self) -> Result<()> {
        match self {
            Self::Color { color } => check_color(color),
            Self::Gradient { from, to, angle } => {
                check_color(from)?;
                check_color(to)?;
                within("Angle", *angle, -360.0, 360.0)
            }
            Self::Image {
                photo,
                crop,
                opacity,
                color,
            } => {
                if photo.fp.len() > 128 {
                    return Err(DocError::Invalid(
                        "A photo fingerprint is at most 128 characters.".into(),
                    ));
                }
                within("Crop centre", crop.cx, 0.0, 1.0)?;
                within("Crop centre", crop.cy, 0.0, 1.0)?;
                within("Zoom", crop.zoom, 1.0, 20.0)?;
                within("Opacity", *opacity, 0.0, 1.0)?;
                check_color(color)
            }
            Self::Texture {
                color, ink, scale, ..
            } => {
                check_color(color)?;
                check_color(ink)?;
                within("Texture scale", *scale, 0.25, 4.0)
            }
        }
    }
}

impl Default for Background {
    fn default() -> Self {
        Self::Color {
            color: DEFAULT_BACKGROUND.into(),
        }
    }
}

impl Spread {
    pub fn blank(id: u32) -> Self {
        Self {
            id,
            background: Background::default(),
            elements: Vec::new(),
            template: None,
            chapter: None,
            design: None,
        }
    }

    /// The page without an album design's colour: the one before it, unless the user has changed
    /// the page since.
    pub fn own_background(&self) -> &Background {
        match self.design.as_ref().and_then(|d| d.page.as_ref()) {
            Some(p) if p.set == self.background => &p.before,
            _ => &self.background,
        }
    }

    /// Gives the spread's elements fresh ids, its design's record following.
    pub(crate) fn renumber(&mut self, mut take: impl FnMut() -> u32) {
        let mut ids = HashMap::new();
        for element in &mut self.elements {
            let new = take();
            ids.insert(element.id(), new);
            element.set_id(new);
        }
        if let Some(design) = &mut self.design {
            design.renumber(&ids);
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
            cover: None,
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
        if let Some(cover) = &self.cover {
            cover.spec.check().map_err(DocError::damaged)?;
        }
        let mut seen = HashSet::new();
        let ids = self
            .all_spreads()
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
