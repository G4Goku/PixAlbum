//! The cover: a photo-wrap hard cover, printed as one flat sheet that wraps round the boards.
//! From left to right: back board, joint, spine, joint, front board; the wrap runs round all
//! of it. The spine's width follows the album: spreads × the paper's thickness + the boards,
//! unless the lab's own figure is typed in.
//!
//! The cover is drawn and exported as a view album (`Album::cover_view`): the album with a preset
//! whose trim is the visible cover and whose bleed is the wrap, and one spread, the cover's. So
//! both renderers, preflight and export draw it as they draw any spread.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::element::within;
use crate::error::{DocError, Result};
use crate::model::{Album, Element, Rect, Spread};
use crate::preset::{Binding, Preset, Size};

const PAPERS_JSON: &str = include_str!("../../../assets/covers/papers.json");
/// The spine's estimate is rounded to this and kept within these.
const SPINE_STEP: f64 = 0.5;
pub const MIN_SPINE_MM: f64 = 3.0;
pub const MAX_SPINE_MM: f64 = 120.0;
/// The preset id of a cover view.
pub const COVER_PRESET: &str = "cover";

/// Paper, by how thick a sheet is (one sheet a spread).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Paper {
    pub id: String,
    pub name: String,
    /// Millimetres a sheet.
    pub mm: f64,
}

#[derive(Deserialize)]
struct Papers {
    papers: Vec<Paper>,
}

static PAPERS: LazyLock<Vec<Paper>> = LazyLock::new(|| {
    serde_json::from_str::<Papers>(PAPERS_JSON)
        .expect("assets/covers/papers.json is valid (tested)")
        .papers
});

/// The papers a spine can be worked out for.
pub fn papers() -> &'static [Paper] {
    &PAPERS
}

pub fn paper(id: &str) -> Option<&'static Paper> {
    PAPERS.iter().find(|p| p.id == id)
}

/// The paper an album of this binding most likely has.
pub fn default_paper(binding: Binding) -> &'static str {
    match binding {
        Binding::PressBook => "photo-thin",
        Binding::Sheet => "photo",
        Binding::Layflat => "layflat",
        Binding::FlushMount => "board-thick",
    }
}

/// The lab's sizes for the cover.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CoverSpec {
    /// A paper id from `papers()`.
    pub paper: String,
    /// The lab's spine width; `None` works it out from the spreads and the paper.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spine_mm: Option<f64>,
    /// Printed past the boards' edges, to fold round them.
    pub wrap_mm: f64,
    /// The hinge between the spine and each board.
    pub joint_mm: f64,
    /// How far the boards stand out past the pages, at the head, tail and fore-edge.
    pub overhang_mm: f64,
    /// Added to the spine for the two boards.
    pub boards_mm: f64,
}

impl CoverSpec {
    pub fn for_binding(binding: Binding) -> Self {
        Self {
            paper: default_paper(binding).into(),
            spine_mm: None,
            wrap_mm: 18.0,
            joint_mm: 8.0,
            overhang_mm: 3.0,
            boards_mm: 5.0,
        }
    }

    pub fn check(&self) -> Result<()> {
        if paper(&self.paper).is_none() {
            let ids: Vec<&str> = PAPERS.iter().map(|p| p.id.as_str()).collect();
            return Err(DocError::Invalid(format!(
                "No paper {:?}; there are {}.",
                self.paper,
                ids.join(", ")
            )));
        }
        if let Some(spine) = self.spine_mm {
            within("Spine width", spine, MIN_SPINE_MM, MAX_SPINE_MM)?;
        }
        within("Wrap", self.wrap_mm, 5.0, 25.0)?;
        within("Joint", self.joint_mm, 0.0, 20.0)?;
        within("Overhang", self.overhang_mm, 0.0, 10.0)?;
        within("Boards", self.boards_mm, 0.0, 10.0)
    }

    /// The spine worked out from `spreads` sheets of the paper, rounded to half a millimetre.
    pub fn estimate(&self, spreads: usize) -> f64 {
        let sheet = paper(&self.paper).map_or(0.0, |p| p.mm);
        let raw = spreads as f64 * sheet + self.boards_mm;
        ((raw / SPINE_STEP).round() * SPINE_STEP).clamp(MIN_SPINE_MM, MAX_SPINE_MM)
    }

    /// The spine in use: the lab's figure, else the estimate.
    pub fn spine(&self, spreads: usize) -> f64 {
        self.spine_mm.unwrap_or_else(|| self.estimate(spreads))
    }

    /// The cover's parts for a page size and spread count.
    pub fn layout(&self, page: Size, spreads: usize) -> CoverBox {
        CoverBox {
            board: page.w + self.overhang_mm,
            joint: self.joint_mm,
            spine: self.spine(spreads),
            h: page.h + 2.0 * self.overhang_mm,
        }
    }
}

/// Where the cover's parts are, in mm from the back board's left edge (the trim, inside the wrap).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CoverBox {
    /// Each board's width.
    pub board: f64,
    pub joint: f64,
    pub spine: f64,
    pub h: f64,
}

/// A part of the cover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    /// The back board and its joint.
    Back,
    Spine,
    /// The front board and its joint.
    Front,
}

impl CoverBox {
    /// Back board + joints + spine + front board.
    pub fn w(&self) -> f64 {
        2.0 * (self.board + self.joint) + self.spine
    }

    /// The spine's left edge.
    pub fn spine_x(&self) -> f64 {
        self.board + self.joint
    }

    /// The front board's left edge.
    pub fn front_x(&self) -> f64 {
        self.spine_x() + self.spine + self.joint
    }

    pub fn zone(&self, x: f64) -> Zone {
        if x < self.spine_x() {
            Zone::Back
        } else if x <= self.spine_x() + self.spine {
            Zone::Spine
        } else {
            Zone::Front
        }
    }

    /// How far a point in `zone` moves when the cover changes from `self` to `to`.
    fn shift(&self, to: &CoverBox, zone: Zone) -> (f64, f64) {
        let dy = (to.h - self.h) / 2.0;
        let dx = match zone {
            Zone::Back => 0.0,
            Zone::Spine => (to.spine_x() + to.spine / 2.0) - (self.spine_x() + self.spine / 2.0),
            Zone::Front => to.front_x() - self.front_x(),
        };
        (dx, dy)
    }
}

/// The album's cover: its design and the lab's sizes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Cover {
    /// Background and elements, in mm from the back board's top-left corner.
    pub spread: Spread,
    pub spec: CoverSpec,
    /// The parts the elements are placed for; `refit` moves them when the cover changes.
    pub laid: CoverBox,
}

impl Element {
    /// Its box, before rotation.
    pub fn rect(&self) -> Rect {
        match self {
            Self::Photo(e) => e.rect,
            Self::Text(e) => e.rect,
            Self::Shape(e) => e.rect,
        }
    }

    pub fn rect_mut(&mut self) -> &mut Rect {
        match self {
            Self::Photo(e) => &mut e.rect,
            Self::Text(e) => &mut e.rect,
            Self::Shape(e) => &mut e.rect,
        }
    }
}

impl Album {
    /// The cover's parts as the album stands now.
    pub fn cover_box(&self) -> Option<CoverBox> {
        let cover = self.cover.as_ref()?;
        Some(cover.spec.layout(self.preset.page, self.spreads.len()))
    }

    /// The cover as an album of one spread, on a preset as big as the cover sheet (trim = the
    /// visible cover, bleed = the wrap), for drawing and export.
    pub fn cover_view(&self) -> Option<Album> {
        let cover = self.cover.as_ref()?;
        let b = self.cover_box()?;
        let preset = Preset {
            id: COVER_PRESET.into(),
            name: "Cover".into(),
            page: Size { w: b.w(), h: b.h },
            pages_per_spread: 1,
            bleed_mm: cover.spec.wrap_mm,
            min_spreads: None,
            max_spreads: None,
            ..self.preset.clone()
        };
        Some(Album {
            preset,
            spreads: vec![cover.spread.clone()],
            cover: None,
            ..self.clone_without_spreads()
        })
    }

    /// Every spread, then the cover's.
    pub fn all_spreads(&self) -> impl Iterator<Item = &Spread> {
        self.spreads
            .iter()
            .chain(self.cover.as_ref().map(|c| &c.spread))
    }

    /// The spread with this id, the cover's included.
    pub fn spread_by_id(&self, id: u32) -> Option<&Spread> {
        self.all_spreads().find(|s| s.id == id)
    }

    pub fn spread_by_id_mut(&mut self, id: u32) -> Option<&mut Spread> {
        if self.cover.as_ref().is_some_and(|c| c.spread.id == id) {
            return self.cover.as_mut().map(|c| &mut c.spread);
        }
        self.spreads.iter_mut().find(|s| s.id == id)
    }

    /// Whether `id` is the cover's spread.
    pub fn is_cover(&self, id: u32) -> bool {
        self.cover.as_ref().is_some_and(|c| c.spread.id == id)
    }

    fn clone_without_spreads(&self) -> Album {
        Album {
            schema: self.schema,
            id: self.id.clone(),
            name: self.name.clone(),
            event: self.event.clone(),
            style: self.style.clone(),
            preset: self.preset.clone(),
            spreads: Vec::new(),
            cover: None,
            next_id: self.next_id,
            revision: self.revision,
            created_ms: self.created_ms,
            modified_ms: self.modified_ms,
        }
    }
}

/// Moves the cover's elements when its parts have changed size (a spread added, the paper or
/// the spine changed), so the back, spine and front keep their designs; then records the new
/// parts. Each part moves as a whole, so undoing the change moves everything back.
pub(crate) fn refit(album: &mut Album) {
    let Some(now) = album.cover_box() else {
        return;
    };
    let Some(cover) = album.cover.as_mut() else {
        return;
    };
    let was = cover.laid;
    if was == now {
        return;
    }
    for e in &mut cover.spread.elements {
        let r = e.rect_mut();
        let (dx, dy) = was.shift(&now, was.zone(r.x + r.w / 2.0));
        r.x += dx;
        r.y += dy;
    }
    cover.laid = now;
}

#[cfg(test)]
#[path = "cover_tests.rs"]
mod tests;
