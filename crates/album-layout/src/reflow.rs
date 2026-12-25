//! Re-flow: an album laid out again at another print size, for parent books and mini books.
//! Each spread keeps its photos, text, shapes and background. Its photo frames keep their
//! layout when that layout fits the new size, else take the best one for the same photos, with
//! crops redone; everything else is scaled to the new spread. Pure: the album given is not
//! changed, and the same inputs give the same copy.

use std::collections::HashMap;

use album_doc::{Album, Element, Preset, Rect, Size};

use crate::Library;
use crate::geometry::SlotRect;
use crate::score::{PhotoInfo, rank, score_with};
use crate::spread::{arrange, group};
use crate::style::tokens_for;

/// Stands in for empty frames and photos of unknown size: 3:2, large enough for any print.
const BLANK: (u32, u32) = (6000, 4000);

/// A spread keeps its layout while that scores within this many points of the best one for its
/// photos at the new size (a 12 × 36 layout squeezed onto a square book usually does not).
const KEEP_WITHIN: f64 = 5.0;

/// A frame keeps its crop when its shape changes by less than this share.
const SAME_SHAPE: f64 = 0.01;

#[derive(Debug, Clone, PartialEq)]
pub struct Reflowed {
    /// The copy, on the new preset; its id and times are the old ones until it is stored.
    pub album: Album,
    /// Spreads whose layout fits the new size.
    pub kept: usize,
    /// Spreads that took another layout for their photos.
    pub changed: usize,
    /// Spreads no layout takes (or free-form ones without a layout that fits), scaled as they
    /// are.
    pub scaled: usize,
    /// Photos placed below the new preset's DPI.
    pub low_ppi: usize,
}

/// From one spread size to another.
#[derive(Debug, Clone, Copy)]
struct Scale {
    x: f64,
    y: f64,
}

impl Scale {
    fn rect(self, r: Rect) -> Rect {
        Rect {
            x: r.x * self.x,
            y: r.y * self.y,
            w: r.w * self.x,
            h: r.h * self.y,
        }
    }

    /// Text by the smaller of the two, so it still fits its box.
    fn text(self) -> f64 {
        self.x.min(self.y)
    }

    fn element(self, e: &mut Element) {
        match e {
            Element::Photo(f) => f.rect = self.rect(f.rect),
            Element::Text(t) => {
                t.rect = self.rect(t.rect);
                t.size_pt *= self.text();
                t.letter_spacing *= self.text();
            }
            Element::Shape(s) => s.rect = self.rect(s.rect),
        }
    }
}

fn rect_of(e: &Element) -> Rect {
    match e {
        Element::Photo(f) => f.rect,
        Element::Text(t) => t.rect,
        Element::Shape(s) => s.rect,
    }
}

fn aspect(r: &Rect) -> f64 {
    r.w.max(1e-9) / r.h.max(1e-9)
}

/// Each slot's old frame (an index into `frames`), by where they sit on their spreads: the
/// nearest centres first, so a kept layout keeps every photo in its place.
fn by_place(frames: &[Rect], old: Size, slots: &[SlotRect], new: Size) -> Vec<usize> {
    let centre = |r: &Rect, s: Size| ((r.x + r.w / 2.0) / s.w, (r.y + r.h / 2.0) / s.h);
    let mut pairs: Vec<(f64, usize, usize)> = Vec::with_capacity(frames.len() * slots.len());
    for (k, slot) in slots.iter().enumerate() {
        let (sx, sy) = centre(&slot.rect, new);
        for (p, frame) in frames.iter().enumerate() {
            let (fx, fy) = centre(frame, old);
            pairs.push(((sx - fx).powi(2) + (sy - fy).powi(2), k, p));
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut order = vec![usize::MAX; slots.len()];
    let mut used = vec![false; frames.len()];
    for (_, k, p) in pairs {
        if order[k] == usize::MAX && !used[p] {
            order[k] = p;
            used[p] = true;
        }
    }
    order
}

/// `album` laid out on `preset`. `photos` gives the size, stars and pick of the photos it
/// places (unknown ones stand in as 3:2); `library` holds the layouts to choose from.
pub fn reflow(
    album: &Album,
    preset: &Preset,
    photos: &HashMap<u32, PhotoInfo>,
    library: &Library,
) -> Reflowed {
    let (old, new) = (album.preset.spread(), preset.spread());
    let scale = Scale {
        x: new.w / old.w,
        y: new.h / old.h,
    };
    let tokens = tokens_for(&album.style, preset);
    let fits = library.fitting(preset, &album.style);
    let blank = PhotoInfo {
        width: BLANK.0,
        height: BLANK.1,
        ..PhotoInfo::default()
    };
    let dpi = f64::from(preset.dpi);
    let mut out = album.clone();
    out.preset = preset.clone();
    let mut next_id = out.next_id;
    let (mut kept, mut changed, mut scaled, mut low_ppi) = (0, 0, 0, 0);
    let mut recent: Vec<String> = Vec::new();

    for spread in &mut out.spreads {
        let g = group(spread);
        for (i, e) in spread.elements.iter_mut().enumerate() {
            if !g.at.contains(&i) {
                scale.element(e);
            }
        }
        if g.at.is_empty() {
            continue;
        }
        let infos: Vec<PhotoInfo> = g
            .photos
            .iter()
            .map(|p| {
                p.as_ref()
                    .and_then(|p| photos.get(&p.id))
                    .filter(|i| i.width > 0 && i.height > 0)
                    .cloned()
                    .unwrap_or_else(|| blank.clone())
            })
            .collect();
        let near: Vec<&str> = recent.iter().map(String::as_str).collect();
        // The spread's own layout, each photo where it was; else the best for its photos.
        let own = spread.template.as_deref().and_then(|t| {
            let fit = fits
                .iter()
                .find(|f| f.layout.id == t && f.slots.len() == g.at.len())?;
            let frames: Vec<Rect> = g.at.iter().map(|&i| rect_of(&spread.elements[i])).collect();
            let order = by_place(&frames, old, &fit.slots, new);
            score_with(fit, &infos, preset, &tokens, &near, order)
        });
        let best = rank(&fits, &infos, preset, &tokens, &near)
            .into_iter()
            .next();
        let own = own.filter(|o| {
            best.as_ref()
                .is_none_or(|b| o.score >= b.score - KEEP_WITHIN)
        });
        let same = own.is_some();
        let Some(r) = own.or(best) else {
            for &i in &g.at {
                scale.element(&mut spread.elements[i]);
            }
            spread.template = None;
            scaled += 1;
            continue;
        };
        if same {
            kept += 1;
        } else {
            changed += 1;
        }
        let r = &r;
        let mut elements = arrange(spread, r, &g, &tokens);
        let at = g.at[0];
        for (k, e) in elements[at..at + r.slots.len()].iter_mut().enumerate() {
            let Element::Photo(f) = e else { continue };
            f.id = next_id;
            next_id += 1;
            if f.photo.is_none() {
                continue;
            }
            if r.crops[k].ppi < dpi {
                low_ppi += 1;
            }
            // The same layout at the same shape: the frame keeps its (perhaps hand-made) crop.
            if let Some(Element::Photo(old)) =
                g.at.get(r.photos[k])
                    .map(|&i| &spread.elements[i])
                    .filter(|_| same)
                && (aspect(&old.rect) / aspect(&f.rect) - 1.0).abs() < SAME_SHAPE
            {
                f.crop = old.crop;
            }
        }
        spread.elements = elements;
        spread.template = Some(r.layout.id.clone());
        recent.insert(0, r.layout.id.clone());
        recent.truncate(2);
    }
    out.next_id = next_id;
    Reflowed {
        album: out,
        kept,
        changed,
        scaled,
        low_ppi,
    }
}

#[cfg(test)]
#[path = "reflow_tests.rs"]
mod tests;
