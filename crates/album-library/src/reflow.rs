//! An album copied at another print size, for the app: the catalog gives its photos' sizes,
//! stars and picks, and `album-layout` lays each spread out again. The original is not changed.

use std::collections::HashMap;

use album_catalog::{Catalog, layout_photos};
use album_doc::{Album, Element, Preset};
use album_layout::{LayoutSpec, PhotoInfo, reflow};

use crate::error::{LibraryError, Result};
use crate::layouts::{library, photo_info};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReflowSummary {
    pub spreads: usize,
    /// Spreads whose layout still suits the new size.
    pub kept: usize,
    /// Spreads that took another layout for their photos.
    pub changed: usize,
    /// Spreads no layout takes, scaled as they are.
    pub scaled: usize,
    /// Photos placed below the new preset's DPI.
    pub low_ppi: usize,
}

/// The name a copy gets when none is given: "Anu & Rahul, Square 12 × 12".
pub fn copy_name(album: &Album, preset: &Preset) -> String {
    format!("{}, {}", album.name, preset.name)
}

/// `album` laid out again on `preset`, named `name` (or `copy_name`), ready to be stored as a new
/// album. `saved` are the user's saved layouts, so spreads laid out with one can keep it.
pub fn reflow_album(
    catalog: &Catalog,
    album: &Album,
    preset: &Preset,
    name: Option<&str>,
    saved: &[LayoutSpec],
) -> Result<(Album, ReflowSummary)> {
    preset.check()?;
    if preset.page == album.preset.page && preset.pages_per_spread == album.preset.pages_per_spread
    {
        return Err(LibraryError::Invalid(format!(
            "The album is already {}: choose another size.",
            album.preset.name
        )));
    }
    let ids: Vec<u32> = album
        .spreads
        .iter()
        .flat_map(|s| &s.elements)
        .filter_map(|e| match e {
            Element::Photo(f) => f.photo.as_ref().map(|p| p.id),
            _ => None,
        })
        .collect();
    let photos: HashMap<u32, PhotoInfo> = layout_photos(catalog.conn(), &ids)?
        .into_iter()
        .map(|(id, k)| (id, photo_info(k.width, k.height, k.rating, k.pick)))
        .collect();
    let lib = library(saved);
    let copy = reflow(album, preset, &photos, &lib);
    let mut out = copy.album;
    out.name = name
        .map(str::trim)
        .filter(|n| !n.is_empty())
        .map_or_else(|| copy_name(album, preset), str::to_owned);
    let summary = ReflowSummary {
        spreads: out.spreads.len(),
        kept: copy.kept,
        changed: copy.changed,
        scaled: copy.scaled,
        low_ppi: copy.low_ppi,
    };
    Ok((out, summary))
}

#[cfg(test)]
#[path = "reflow_tests.rs"]
mod tests;
