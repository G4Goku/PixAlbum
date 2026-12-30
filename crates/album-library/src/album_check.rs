//! What a person should look at again in an album, worked out without looking: photos over the
//! fold, hard crops, repeats and overlaps. For Claude Code, which then looks only at the spreads
//! named here. Print problems (resolution, bleed, empty frames) are preflight's.

use std::collections::{BTreeMap, HashMap};

use album_catalog::{BuildRow, Catalog, build_photos};
use album_doc::{Album, Background, Crop, Element, PhotoFrame, Rect, Spread};
use album_layout::placement;

use crate::error::Result;

/// A photo reaching less than this over the fold (mm) only touches it.
const TOUCH_MM: f64 = 2.0;
/// Under this share of the photo showing, the crop may have cut someone. A wide photo in a tall
/// frame shows about half as a matter of course.
const HARD_CROP: f64 = 0.4;
/// A photo fainter than this is a background, not one of the spread's photos.
const FAINT: f64 = 0.6;
/// Photos overlapping by less than this share of the smaller one only touch.
const OVERLAP: f64 = 0.05;
/// A photo over at least this share of the spread is what others lie on.
const BACKDROP: f64 = 0.45;
/// The same layout again within this many spreads is noticed.
const APART: usize = 5;

/// What to look at, by spread (positions from 0), and what concerns the whole album.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AlbumNotes {
    pub spreads: BTreeMap<usize, Vec<SpreadNote>>,
    /// Spreads where a sharp photo lies on another sharp one.
    pub overlaps: Vec<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SpreadNote {
    /// A photo reaches over the fold.
    Fold { photo: u32 },
    /// The crop shows only this share (0–1) of the photo.
    Crop { photo: u32, shown: f64 },
    /// The photo is on an earlier spread (or twice on this one).
    Again { photo: u32, on: usize },
    /// An earlier spread has another shot of the same burst.
    Burst { photo: u32, other: u32, on: usize },
    /// The spread before with the same layout, a few spreads back.
    SameLayout { on: usize },
}

/// Checks every spread of `album`; the catalog gives the photos' sizes and bursts.
pub fn check_album(catalog: &Catalog, album: &Album) -> Result<AlbumNotes> {
    let known = photos(catalog, album)?;
    let mut out = AlbumNotes::default();
    // Where each photo, and each burst, was first seen.
    let mut seen: HashMap<u32, usize> = HashMap::new();
    let mut bursts: HashMap<u32, (u32, usize)> = HashMap::new();
    for (at, spread) in album.spreads.iter().enumerate() {
        let mut notes = Vec::new();
        for (photo, rect, crop) in placed(album, spread) {
            if crosses(album, rect) {
                notes.push(SpreadNote::Fold { photo });
            }
            let row = known.get(&photo);
            if let Some(shown) = row.and_then(|r| shown(r, rect, crop))
                && shown < HARD_CROP
            {
                notes.push(SpreadNote::Crop { photo, shown });
            }
            if let Some(&on) = seen.get(&photo) {
                notes.push(SpreadNote::Again { photo, on });
                continue;
            }
            seen.insert(photo, at);
            if let Some(burst) = row.and_then(|r| r.burst) {
                match bursts.get(&burst) {
                    Some(&(other, on)) => notes.push(SpreadNote::Burst { photo, other, on }),
                    None => _ = bursts.insert(burst, (photo, at)),
                }
            }
        }
        if let Some(on) = same_layout(album, at) {
            notes.push(SpreadNote::SameLayout { on });
        }
        if overlaps(album, spread) {
            out.overlaps.push(at);
        }
        if !notes.is_empty() {
            out.spreads.insert(at, notes);
        }
    }
    Ok(out)
}

/// The catalog's facts about the album's photos.
fn photos(catalog: &Catalog, album: &Album) -> Result<HashMap<u32, BuildRow>> {
    let mut ids: Vec<u32> = album
        .spreads
        .iter()
        .flat_map(|s| placed(album, s))
        .map(|(id, ..)| id)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let ids: Vec<String> = ids.iter().map(u32::to_string).collect();
    let rows = build_photos(catalog.conn(), &format!("id:{}", ids.join(",")))?;
    Ok(rows.into_iter().map(|r| (r.id, r)).collect())
}

fn frames(spread: &Spread) -> impl Iterator<Item = &PhotoFrame> {
    spread.elements.iter().filter_map(|e| match e {
        Element::Photo(f) if !f.hidden && f.photo.is_some() => Some(f),
        _ => None,
    })
}

/// The spread's photos with their place, a background photo first.
fn placed(album: &Album, spread: &Spread) -> Vec<(u32, Rect, Crop)> {
    let mut out = Vec::new();
    if let Background::Image { photo, crop, .. } = &spread.background {
        let size = album.preset.spread();
        let whole = Rect {
            x: 0.0,
            y: 0.0,
            w: size.w,
            h: size.h,
        };
        out.push((photo.id, whole, *crop));
    }
    out.extend(frames(spread).filter_map(|f| Some((f.photo.as_ref()?.id, f.rect, f.crop))));
    out
}

fn crosses(album: &Album, r: Rect) -> bool {
    album
        .preset
        .fold_x()
        .is_some_and(|x| r.x < x - TOUCH_MM && r.x + r.w > x + TOUCH_MM)
}

/// The share of the photo that shows in its frame; None when its size is not known.
fn shown(row: &BuildRow, r: Rect, crop: Crop) -> Option<f64> {
    if row.width == 0 || row.height == 0 {
        return None;
    }
    let (iw, ih) = (f64::from(row.width), f64::from(row.height));
    let [_, _, w, h] = placement(iw, ih, r.w, r.h, crop);
    Some((r.w / w).min(1.0) * (r.h / h).min(1.0))
}

/// The nearest spread before this one, within a few, that has the same layout of two or more
/// photos.
fn same_layout(album: &Album, at: usize) -> Option<usize> {
    let spread = &album.spreads[at];
    let layout = spread.template.as_ref()?;
    if frames(spread).count() < 2 {
        return None;
    }
    (at.saturating_sub(APART)..at).rev().find(|&i| {
        let s = &album.spreads[i];
        s.template.as_ref() == Some(layout) && frames(s).count() >= 2
    })
}

/// Whether a sharp photo lies on another sharp one that is no backdrop.
fn overlaps(album: &Album, spread: &Spread) -> bool {
    let size = album.preset.spread();
    let sharp: Vec<Rect> = frames(spread)
        .filter(|f| f.opacity >= FAINT && !f.mask.as_ref().is_some_and(|m| m.is_soft()))
        .map(|f| f.rect)
        .filter(|r| r.w * r.h < BACKDROP * size.w * size.h)
        .collect();
    sharp.iter().enumerate().any(|(i, a)| {
        sharp[i + 1..].iter().any(|b| {
            let w = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
            let h = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
            w > 0.0 && h > 0.0 && w * h > OVERLAP * (a.w * a.h).min(b.w * b.h)
        })
    })
}

#[cfg(test)]
#[path = "album_check_tests.rs"]
mod tests;
