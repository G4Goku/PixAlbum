//! Layout suggestions for a spread of an album, and applying one. The catalog gives each photo's
//! size, stars and pick; `album-layout` ranks and arranges. Shared by the app and MCP.

use album_catalog::{Catalog, layout_photos};
use album_doc::{Album, Background, Edit, Element, FrameMask, PhotoFrame, Rect};
use album_layout::{
    Group, LayoutSpec, Library, Look, Node, Parts, PhotoInfo, Ranked, Setting, Why, arrange, dress,
    group, rank, saved_spec, tokens_for,
};

use crate::album_designs;
use crate::error::{LibraryError, Result};
use crate::spread_colors::SpreadColors;

/// The most suggestions one call gives.
pub const MAX_SUGGESTIONS: usize = 24;

/// The most empty frames a layout is asked for on a spread without photo frames.
pub const MAX_BLANK: u32 = 12;

/// Stands in for empty frames and photos of unknown size: 3:2, large enough for any print.
const BLANK: (u32, u32) = (6000, 4000);

#[derive(Debug, Clone, PartialEq)]
pub struct Suggestion {
    pub id: String,
    /// One of the user's saved layouts.
    pub saved: bool,
    /// Out of 100.
    pub score: f64,
    /// What costs it most, if anything does.
    pub reason: Option<String>,
    pub frames: Vec<SuggestedFrame>,
    /// An album design's page colour.
    pub page: Option<Background>,
    /// Its blocks, lines and words, bottom first, each with how many frames lie under it.
    pub decor: Vec<(u32, Element)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SuggestedFrame {
    pub rect: Rect,
    pub photo: Option<u32>,
    /// Where the photo lands, as fractions of the frame: x, y, width, height.
    pub image: [f64; 4],
    /// How an album design shows the photo; None for plain.
    pub shown: Option<FrameShown>,
}

/// A photo's look in an album design.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameShown {
    pub opacity: f64,
    pub mono: bool,
    /// The width of its white edge; 0 for none.
    pub edge_mm: f64,
    pub radius_mm: f64,
    pub corners_mm: Option<[f64; 4]>,
    pub mask: Option<FrameMask>,
}

impl FrameShown {
    fn of(f: &PhotoFrame) -> Option<Self> {
        let shown = Self {
            opacity: f.opacity,
            mono: f.adjust.as_ref().is_some_and(|a| a.mono),
            edge_mm: f.border.as_ref().map_or(0.0, |b| b.width_mm),
            radius_mm: f.radius_mm,
            corners_mm: f.corners_mm,
            mask: f.mask,
        };
        let plain = Self {
            opacity: 1.0,
            mono: false,
            edge_mm: 0.0,
            radius_mm: 0.0,
            corners_mm: None,
            mask: None,
        };
        (shown != plain).then_some(shown)
    }
}

/// The spread's place, the frames a layout arranges, and the facts about their photos.
pub(crate) struct Spread {
    pub(crate) index: usize,
    pub(crate) group: Group,
    pub(crate) photos: Vec<PhotoInfo>,
    /// Layouts of the spreads just before, nearest first.
    pub(crate) recent: Vec<String>,
}

pub(crate) fn spread(
    catalog: &Catalog,
    album: &Album,
    id: u32,
    count: Option<u32>,
) -> Result<Spread> {
    let index = album
        .spread_index(id)
        .ok_or_else(|| LibraryError::NotFound(format!("No spread with id {id}.")))?;
    let group = group(&album.spreads[index]);
    let ids: Vec<u32> = group.photos.iter().flatten().map(|p| p.id).collect();
    let known = layout_photos(catalog.conn(), &ids)?;
    let info = photo_info;
    let blank = blank_info();
    let photos: Vec<PhotoInfo> = if group.photos.is_empty() {
        vec![blank; count.unwrap_or(0).min(MAX_BLANK) as usize]
    } else {
        group
            .photos
            .iter()
            .map(|p| match p.as_ref().and_then(|p| known.get(&p.id)) {
                Some(k) if k.width > 0 && k.height > 0 => info(k.width, k.height, k.rating, k.pick),
                _ => blank.clone(),
            })
            .collect()
    };
    let recent = album.spreads[..index]
        .iter()
        .rev()
        .take(2)
        .filter_map(|s| s.template.clone())
        .collect();
    Ok(Spread {
        index,
        group,
        photos,
        recent,
    })
}

/// An empty frame's stand-in photo.
pub(crate) fn blank_info() -> PhotoInfo {
    photo_info(BLANK.0, BLANK.1, 0, false)
}

/// What layouts need to know about a photo, from the catalog (faces arrive with Step 8).
pub(crate) fn photo_info(width: u32, height: u32, rating: u8, pick: bool) -> PhotoInfo {
    PhotoInfo {
        width,
        height,
        faces: Vec::new(),
        rating,
        pick,
        ..PhotoInfo::default()
    }
}

/// The built-in layouts and the saved ones; saved ones that do not load are left out.
/// A layout's shape in the notation, for Claude Code: the tree of a whole page or spread,
/// `left | right` for a pair of pages (`_` an empty page), or how many frames a free-form one
/// has. None for an unknown id.
pub fn layout_shape(id: &str, saved: &[LayoutSpec]) -> Option<String> {
    let lib = library(saved);
    let layout = lib.get(id).or_else(|| Library::album_designs().get(id))?;
    Some(match &layout.parts {
        Parts::Whole(node) => node.to_string(),
        Parts::Pages([left, right]) => {
            let page = |n: &Option<Node>| n.as_ref().map_or_else(|| "_".into(), Node::to_string);
            format!("{} | {}", page(left), page(right))
        }
        Parts::Free(slots) => format!("free-form, {} frames", slots.len()),
    })
}

pub(crate) fn library(saved: &[LayoutSpec]) -> Library {
    Library::builtin().with(saved).unwrap_or_else(|err| {
        tracing::warn!(%err, "saved layouts left out");
        Library::builtin().clone()
    })
}

fn ranked<'a>(lib: &'a Library, album: &Album, s: &Spread) -> Vec<Ranked<'a>> {
    if s.photos.is_empty() {
        return Vec::new();
    }
    let preset = &album.preset;
    let fits = lib.fitting(preset, &album.style);
    let recent: Vec<&str> = s.recent.iter().map(String::as_str).collect();
    rank(
        &fits,
        &s.photos,
        preset,
        &tokens_for(&album.style, preset),
        &recent,
    )
}

/// Costs that come from the photos themselves rather than the layout's shape.
fn about_photos(why: Why) -> bool {
    matches!(
        why,
        Why::Crop | Why::FacesCut | Why::FacesInGutter | Why::Resolution | Why::Shape
    )
}

/// The best layouts for the spread's unlocked photo frames, or for `count` empty frames when it
/// has none.
pub fn suggest(
    catalog: &Catalog,
    album: &Album,
    spread_id: u32,
    saved: &[LayoutSpec],
    count: Option<u32>,
) -> Result<Vec<Suggestion>> {
    let s = spread(catalog, album, spread_id, count)?;
    let lib = library(saved);
    // Empty frames stand in for 3:2 photos: what a layout would do to photos means nothing yet.
    let no_photos = s.group.photos.iter().all(Option::is_none);
    Ok(ranked(&lib, album, &s)
        .into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|r| suggestion(&r, &s.group, no_photos))
        .collect())
}

/// A ranked layout as the app and MCP list it. `no_photos`: every frame is empty.
pub(crate) fn suggestion(r: &Ranked, group: &Group, no_photos: bool) -> Suggestion {
    let photo_of = |k: usize| group.photos.get(r.photos[k])?.as_ref().map(|p| p.id);
    Suggestion {
        id: r.layout.id.clone(),
        saved: r.layout.id.starts_with("saved-"),
        score: r.score,
        reason: r
            .reasons
            .iter()
            .find(|w| !(no_photos && about_photos(w.why)))
            .map(|w| w.text.clone()),
        frames: (0..r.slots.len())
            .map(|k| SuggestedFrame {
                rect: r.slots[k].rect,
                photo: photo_of(k),
                image: r.images[k],
                shown: None,
            })
            .collect(),
        page: None,
        decor: Vec::new(),
    }
}

/// `suggestion` with the look an album design would have on the spread.
pub(crate) fn dressed_suggestion(r: &Ranked, s: &Spread, album: &Album, look: &Look) -> Suggestion {
    let tokens = tokens_for(&album.style, &album.preset);
    let with = Setting {
        preset: &album.preset,
        tokens: &tokens,
        look: Some(look),
    };
    let page = album.spreads[s.index].own_background();
    let dressed = dress(r, &s.group, page, &with);
    let mut out = suggestion(r, &s.group, s.photos.is_empty());
    for (frame, f) in out.frames.iter_mut().zip(&dressed.frames) {
        frame.shown = FrameShown::of(f);
    }
    out.page = dressed.page;
    out.decor = dressed
        .decor
        .into_iter()
        .map(|(over, e)| (over as u32, e))
        .collect();
    out
}

/// The edit that lays the spread out with `layout` (an album design may have more frames than the
/// spread has photos), worked out afresh from the album as it is. `colors` dresses a design in its
/// look; None places its photos only.
pub fn apply(
    catalog: &Catalog,
    album: &Album,
    spread_id: u32,
    layout: &str,
    saved: &[LayoutSpec],
    count: Option<u32>,
    colors: Option<&SpreadColors>,
) -> Result<Edit> {
    if Library::album_designs().get(layout).is_some() {
        return album_designs::apply(catalog, album, spread_id, layout, colors);
    }
    let s = spread(catalog, album, spread_id, count)?;
    if s.photos.is_empty() {
        return Err(LibraryError::Invalid(
            "Choose how many frames to lay out on this spread.".into(),
        ));
    }
    let lib = library(saved);
    let all = ranked(&lib, album, &s);
    let chosen = all.iter().find(|r| r.layout.id == layout).ok_or_else(|| {
        LibraryError::NotFound(format!(
            "Layout {layout} does not fit this spread's photos."
        ))
    })?;
    Ok(lay_out(album, &s, chosen, None))
}

pub(crate) fn lay_out(album: &Album, s: &Spread, chosen: &Ranked, look: Option<&Look>) -> Edit {
    let spread = &album.spreads[s.index];
    let tokens = tokens_for(&album.style, &album.preset);
    let with = Setting {
        preset: &album.preset,
        tokens: &tokens,
        look,
    };
    let laid = arrange(spread, chosen, &s.group, &with, album.next_id);
    Edit::SetLayout {
        spread: spread.id,
        template: Some(chosen.layout.id.clone()),
        elements: laid.elements,
        background: Some(laid.background).filter(|b| *b != spread.background),
        design: laid.design.map(Box::new),
    }
}

/// The spread's photo frames as a layout to save (the store gives it its id).
pub fn spread_layout(album: &Album, spread_id: u32) -> Result<LayoutSpec> {
    let i = album
        .spread_index(spread_id)
        .ok_or_else(|| LibraryError::NotFound(format!("No spread with id {spread_id}.")))?;
    saved_spec(&album.spreads[i], &album.preset, "saved-new").ok_or_else(|| {
        LibraryError::Invalid("Add photo frames to the spread before saving its layout.".into())
    })
}

#[cfg(test)]
#[path = "layouts_tests.rs"]
pub(crate) mod tests;
