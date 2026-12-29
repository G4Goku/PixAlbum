//! Album designs: spreads of finished albums to lay a spread out with by hand (Step 7B). Unlike a
//! suggested layout, a design may have more frames than the spread has photos; the rest stay
//! empty. One with too few is not offered, so no photo is ever dropped.

use album_catalog::Catalog;
use album_doc::{Album, Edit, Preset};
use album_layout::{Library, Look, Ranked, score, tokens_for};

use crate::error::{LibraryError, Result};
use crate::layouts::{
    Spread, Suggestion, blank_info, dressed_suggestion, lay_out, spread, suggestion,
};
use crate::spread_colors::SpreadColors;

/// Width over height of the spreads each album's designs come from, by the first letter of the id.
const SHAPES: [(char, f64); 6] = [
    ('a', 24.0 / 16.0),
    ('b', 30.0 / 12.0),
    ('c', 30.0 / 12.0),
    ('d', 30.0 / 12.0),
    ('e', 32.0 / 12.0),
    ('f', 24.0 / 15.0),
];

/// The designs with room for the spread's photos, the closest count first, then the best score.
/// On a spread without photos: all of them, fewest frames first, those from an album shaped most
/// like this one before the others.
///
/// `colors` shows them in their look; None shows the photo places only.
pub fn album_designs(
    catalog: &Catalog,
    album: &Album,
    spread_id: u32,
    colors: Option<&SpreadColors>,
) -> Result<Vec<Suggestion>> {
    let s = filled(catalog, album, spread_id)?;
    let look = look(album, &s, colors);
    let empty = s.photos.is_empty();
    let mut found = placed(album, &s, None);
    // Stable: equal designs keep the file's order.
    found.sort_by(|a, b| {
        let by_score = if empty {
            stretch(&a.layout.id, &album.preset).total_cmp(&stretch(&b.layout.id, &album.preset))
        } else {
            b.score.total_cmp(&a.score)
        };
        a.slots.len().cmp(&b.slots.len()).then(by_score)
    });
    Ok(found
        .iter()
        .map(|r| match &look {
            Some(look) => dressed_suggestion(r, &s, album, look),
            None => suggestion(r, &s.group, empty),
        })
        .collect())
}

/// How much a design is stretched on the preset: 0 on a spread of the shape it was made for.
fn stretch(id: &str, preset: &Preset) -> f64 {
    let spread = preset.spread();
    SHAPES
        .iter()
        .find(|(letter, _)| id.starts_with(*letter))
        .map_or(f64::MAX, |(_, shape)| {
            (spread.w / spread.h / shape).ln().abs()
        })
}

/// The edit that lays the spread out with the design `id`.
pub(crate) fn apply(
    catalog: &Catalog,
    album: &Album,
    spread_id: u32,
    id: &str,
    colors: Option<&SpreadColors>,
) -> Result<Edit> {
    let s = filled(catalog, album, spread_id)?;
    let found = placed(album, &s, Some(id));
    let chosen = found.first().ok_or_else(|| {
        LibraryError::NotFound(format!("Layout {id} does not fit this spread's photos."))
    })?;
    let look = look(album, &s, colors);
    Ok(lay_out(album, &s, chosen, look.as_ref()))
}

fn look(album: &Album, s: &Spread, colors: Option<&SpreadColors>) -> Option<Look> {
    let tokens = tokens_for(&album.style, &album.preset);
    Some(colors?.look(&s.group.photos, &tokens))
}

/// The spread with only its filled frames as photos: a design replaces the empty ones. In id
/// order, not stacking order, so that a list of designs stays true after one is applied.
fn filled(catalog: &Catalog, album: &Album, spread_id: u32) -> Result<Spread> {
    let mut s = spread(catalog, album, spread_id, None)?;
    let photos = s.group.photos.into_iter().zip(s.group.adjust);
    let mut both: Vec<_> = photos.zip(s.photos).collect();
    both.retain(|((photo, _), _)| photo.is_some());
    both.sort_by_key(|((photo, _), _)| photo.as_ref().map(|p| p.id));
    let photos: Vec<_>;
    (photos, s.photos) = both.into_iter().unzip();
    (s.group.photos, s.group.adjust) = photos.into_iter().unzip();
    Ok(s)
}

/// The designs (or only `id`) that hold the spread's photos and print them sharp enough. Designs
/// are two-page spreads; a single page gets none.
fn placed(album: &Album, s: &Spread, id: Option<&str>) -> Vec<Ranked<'static>> {
    let preset = &album.preset;
    if preset.fold_x().is_none() {
        return Vec::new();
    }
    let tokens = tokens_for(&album.style, preset);
    let recent: Vec<&str> = s.recent.iter().map(String::as_str).collect();
    Library::album_designs()
        .fitting(preset, &album.style)
        .iter()
        .filter(|f| id.is_none_or(|id| f.layout.id == id))
        .filter(|f| f.slots.len() >= s.photos.len())
        .filter_map(|f| {
            let mut photos = s.photos.clone();
            photos.resize(f.slots.len(), blank_info());
            score(f, &photos, preset, &tokens, &recent)
        })
        .collect()
}

#[cfg(test)]
#[path = "album_designs_tests.rs"]
mod tests;
