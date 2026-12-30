//! Contact sheets for Claude's `view`: spreads or photos drawn from the preview cache with
//! `album_render`'s sheets, each photo tagged with its id (and its PPI when it prints soft, from
//! the catalog's photo sizes), as one JPEG. Nothing is decoded from
//! the originals: a photo without cached images is left out of the picture.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use album_catalog::{fingerprints, layout_photos};
use album_doc::{Album, Background, Element};
use album_library::{CachedImage, cache_path};
use album_mcp::{Sheet, SheetOf, photo_id};
use album_render::{
    Fonts, Image, Images, Tags, WithLooks, decode, encode_jpeg, photo_layout, photo_sheet,
    spread_layout, spread_sheet, spread_tags,
};
use tauri::{AppHandle, Manager};

use crate::commands::export::fonts_dir;
use crate::commands::fonts::drawing_fonts;
use crate::protocol::make_again;
use crate::state::AppState;

const QUALITY: u32 = 80;
/// A photo drawn at most this many px (its frame's long side times the crop's zoom) takes the
/// 256 px thumbnail; one drawn larger, the 2048 px preview.
const THUMB_PX: f64 = 256.0;

pub fn sheet(app: &AppHandle, of: &SheetOf, width: u32) -> Result<Sheet, String> {
    let state = app.state::<AppState>();
    let cache = state.cache_dir();
    let fonts = fonts_dir(app)
        .ok()
        .and_then(|dir| match of {
            SheetOf::Spreads { album, .. } => drawing_fonts(&state, &dir, album).ok(),
            SheetOf::Photos(_) => Fonts::load(&dir).ok(),
        })
        .unwrap_or_else(Fonts::none);
    let tag = |id: u32| photo_id(i64::from(id));
    let (drawn, layout, missing, soft) = match of {
        SheetOf::Spreads {
            album,
            spreads,
            overview,
        } => {
            let layout = spread_layout(album, spreads.len(), width, *overview);
            let shown = &spreads[..layout.shown()];
            let mut wanted = drawn_sizes(album, shown, f64::from(layout.px_per_mm));
            fill_fingerprints(&state, &mut wanted);
            let images = Cached::read(cache, &wanted);
            let sizes = photo_sizes(&state, &wanted);
            let size = |id: u32| sizes.get(&id).copied();
            let tags = Tags {
                photo: &tag,
                size: &size,
            };
            let tags = (!*overview).then_some(&tags);
            let soft = tags.map_or(0, |tags| {
                shown
                    .iter()
                    .map(|&i| {
                        spread_tags(album, i, tags)
                            .iter()
                            .filter(|t| t.warn)
                            .count()
                    })
                    .sum()
            });
            let looks = crate::commands::looks::looks_of(&state);
            let with = WithLooks {
                images: &images,
                looks: &looks,
            };
            let drawn = spread_sheet(album, shown, &layout, &with, &fonts, tags);
            (drawn, layout, images.missing, soft)
        }
        SheetOf::Photos(photos) => {
            let layout = photo_layout(photos.len(), width);
            let shown = &photos[..layout.shown()];
            let across = layout.cells.first().map_or(0.0, |c| f64::from(c.width()));
            let wanted = shown
                .iter()
                .map(|(id, fp)| (*id, (fp.clone(), across)))
                .collect();
            let images = Cached::read(cache, &wanted);
            let ids: Vec<u32> = shown.iter().map(|(id, _)| *id).collect();
            let drawn = photo_sheet(&ids, &layout, &images, &fonts, &tag);
            (drawn, layout, images.missing, 0)
        }
    };
    if !missing.is_empty() {
        let ids: Vec<i64> = missing.iter().map(|&id| i64::from(id)).collect();
        make_again(app, &state, &ids);
    }
    let image = drawn.map_err(|e| format!("Could not draw the sheet: {e}"))?;
    let jpeg = encode_jpeg(&image, QUALITY).ok_or("Could not encode the sheet.")?;
    Ok(Sheet {
        jpeg,
        width: layout.width as u32,
        height: layout.height as u32,
        shown: layout.shown(),
        missing: missing.len(),
        soft,
    })
}

/// Upright pixel sizes of the photos drawn, from the catalog; unknown ones are left out.
fn photo_sizes(state: &AppState, wanted: &HashMap<u32, (String, f64)>) -> HashMap<u32, (u32, u32)> {
    let ids: Vec<u32> = wanted.keys().copied().collect();
    let project = state.project();
    let Some(found) = project
        .as_ref()
        .and_then(|p| layout_photos(p.catalog().conn(), &ids).ok())
    else {
        return HashMap::new();
    };
    found
        .into_iter()
        .filter(|(_, p)| p.width > 0 && p.height > 0)
        .map(|(id, p)| (id, (p.width, p.height)))
        .collect()
}

/// The photos on these spreads from their cached thumbnails: enough to measure each frame's
/// colour for the export's consistency check.
pub(crate) fn thumbnails(state: &AppState, album: &Album, spreads: &[usize]) -> impl Images {
    let mut wanted = drawn_sizes(album, spreads, 0.0);
    fill_fingerprints(state, &mut wanted);
    Cached::read(state.cache_dir(), &wanted)
}

/// The photos on these spreads from the preview cache, each in the cached size that suits how
/// many pixels it is drawn across at `ppm` (pixels per mm). Its `missing` ones have nothing cached.
pub(crate) fn previews(state: &AppState, album: &Album, spreads: &[usize], ppm: f64) -> Cached {
    let mut wanted = drawn_sizes(album, spreads, ppm);
    fill_fingerprints(state, &mut wanted);
    Cached::read(state.cache_dir(), &wanted)
}

/// Every photo on the album's spreads and its cover from the preview cache, for pages drawn
/// `width` pixels across their trim (client proofs).
pub(crate) fn album_previews(state: &AppState, album: &Album, width: f64) -> Cached {
    let all: Vec<usize> = (0..album.spreads.len()).collect();
    let mut wanted = drawn_sizes(album, &all, width / album.preset.spread().w);
    if let Some(cover) = album.cover_view() {
        for (id, (fp, px)) in drawn_sizes(&cover, &[0], width / cover.preset.spread().w) {
            let entry = wanted.entry(id).or_insert_with(|| (fp, 0.0));
            entry.1 = entry.1.max(px);
        }
    }
    fill_fingerprints(state, &mut wanted);
    Cached::read(state.cache_dir(), &wanted)
}

/// Each photo on the spreads: its fingerprint and the most pixels it is drawn across.
fn drawn_sizes(album: &Album, spreads: &[usize], ppm: f64) -> HashMap<u32, (String, f64)> {
    let mut wanted: HashMap<u32, (String, f64)> = HashMap::new();
    let mut note = |id: u32, fp: &str, px: f64| {
        let entry = wanted.entry(id).or_insert_with(|| (fp.to_owned(), 0.0));
        entry.1 = entry.1.max(px);
    };
    let bleed = album.preset.spread_with_bleed();
    for spread in spreads.iter().filter_map(|&i| album.spreads.get(i)) {
        if let Background::Image { photo, crop, .. } = &spread.background {
            note(
                photo.id,
                &photo.fp,
                bleed.w.max(bleed.h) * ppm * crop.zoom.max(1.0),
            );
        }
        for e in &spread.elements {
            if let Element::Photo(f) = e
                && let Some(photo) = &f.photo
            {
                let px = f.rect.w.max(f.rect.h) * ppm * f.crop.zoom.max(1.0);
                note(photo.id, &photo.fp, px);
            }
        }
    }
    wanted
}

/// Photo references saved without a fingerprint get theirs from the catalog.
fn fill_fingerprints(state: &AppState, wanted: &mut HashMap<u32, (String, f64)>) {
    let missing: Vec<u32> = wanted
        .iter()
        .filter(|(_, (fp, _))| fp.is_empty())
        .map(|(id, _)| *id)
        .collect();
    if missing.is_empty() {
        return;
    }
    let project = state.project();
    let Some(found) = project
        .as_ref()
        .and_then(|p| fingerprints(p.catalog().conn(), &missing).ok())
    else {
        return;
    };
    for (id, fp) in found {
        if let Some(entry) = wanted.get_mut(&id) {
            entry.0 = fp;
        }
    }
}

/// Photos read from the preview cache, decoded when drawn, and the ones with nothing cached.
pub(crate) struct Cached {
    images: HashMap<u32, Image>,
    pub(crate) missing: Vec<u32>,
}

impl Cached {
    fn read(cache: &Path, wanted: &HashMap<u32, (String, f64)>) -> Self {
        let mut images = HashMap::new();
        let mut missing = Vec::new();
        for (&id, (fp, px)) in wanted {
            if fp.is_empty() {
                missing.push(id);
                continue;
            }
            // Not the EXIF thumbnail: it may not be turned upright.
            let order = if *px <= THUMB_PX {
                [CachedImage::Thumb, CachedImage::Preview]
            } else {
                [CachedImage::Preview, CachedImage::Thumb]
            };
            let image = order
                .iter()
                .find_map(|&kind| fs::read(cache_path(cache, fp, kind)).ok())
                .and_then(|bytes| decode(&bytes));
            match image {
                Some(image) => {
                    images.insert(id, image);
                }
                None => missing.push(id),
            }
        }
        Self { images, missing }
    }
}

impl Images for Cached {
    fn image(&self, photo: u32) -> Option<Image> {
        self.images.get(&photo).cloned()
    }
}

/// Photos of a contact sheet from the preview cache, each read when it is drawn and let go
/// after, so a sheet of a whole shoot does not hold it in memory.
pub(crate) struct OneByOne {
    cache: PathBuf,
    fingerprints: HashMap<u32, String>,
}

impl OneByOne {
    pub(crate) fn new(state: &AppState, ids: &[u32]) -> Self {
        let mut wanted = ids
            .iter()
            .map(|&id| (id, (String::new(), 0.0)))
            .collect::<HashMap<_, _>>();
        fill_fingerprints(state, &mut wanted);
        Self {
            cache: state.cache_dir().to_path_buf(),
            fingerprints: wanted.into_iter().map(|(id, (fp, _))| (id, fp)).collect(),
        }
    }
}

impl Images for OneByOne {
    fn image(&self, photo: u32) -> Option<Image> {
        let fp = self.fingerprints.get(&photo).filter(|fp| !fp.is_empty())?;
        [CachedImage::Preview, CachedImage::Thumb]
            .iter()
            .find_map(|&kind| fs::read(cache_path(&self.cache, fp, kind)).ok())
            .and_then(|bytes| decode(&bytes))
    }
}
