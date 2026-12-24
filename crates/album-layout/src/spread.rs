//! Layouts on a real spread: which frames a layout arranges, the element stack once a ranked
//! layout is applied, and a spread saved as a layout of the user's own.

use album_doc::{Crop, Element, PhotoFrame, PhotoRef, Preset, Shadow, Spread, Stroke};

use crate::score::Ranked;
use crate::style::Tokens;
use crate::template::{FreeSlot, LayoutSpec, Scope};

/// The frames a layout arranges: the spread's unlocked photo frames, in stacking order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Group {
    /// Their places in the spread's stack.
    pub at: Vec<usize>,
    /// Their photos; `None` for an empty frame.
    pub photos: Vec<Option<PhotoRef>>,
}

pub fn group(spread: &Spread) -> Group {
    let mut g = Group::default();
    for (i, e) in spread.elements.iter().enumerate() {
        if let Element::Photo(f) = e
            && !f.locked
        {
            g.at.push(i);
            g.photos.push(f.photo.clone());
        }
    }
    g
}

/// A frame's look: border, corner radius and shadow.
type Look = (Option<Stroke>, f64, Option<Shadow>);

/// The spread's stack with `ranked` applied: its frames (id 0, so they get new ids) where the
/// group's first frame was, everything else in its order. Photos follow the ranking's
/// assignment (an index into `group.photos`; past its end, an empty frame). The look is the
/// first old frame's that has one, else the style's.
pub fn arrange(spread: &Spread, ranked: &Ranked, group: &Group, tokens: &Tokens) -> Vec<Element> {
    let look: Look = group
        .at
        .iter()
        .find_map(|&i| match &spread.elements[i] {
            Element::Photo(f) if f.border.is_some() || f.radius_mm > 0.0 || f.shadow.is_some() => {
                Some((f.border.clone(), f.radius_mm, f.shadow.clone()))
            }
            _ => None,
        })
        .unwrap_or_else(|| {
            (
                tokens.border.clone(),
                tokens.radius_mm,
                tokens.shadow.clone(),
            )
        });
    let frames = ranked.slots.iter().enumerate().map(|(k, slot)| {
        let photo = ranked
            .photos
            .get(k)
            .and_then(|&p| group.photos.get(p).cloned().flatten());
        let mut f = PhotoFrame::new(0, slot.rect);
        f.crop = if photo.is_some() {
            ranked.crops[k].crop
        } else {
            Crop::default()
        };
        f.photo = photo;
        (f.border, f.radius_mm, f.shadow) = look.clone();
        Element::Photo(f)
    });
    let at = group.at.first().copied().unwrap_or(0);
    let mut out: Vec<Element> = spread
        .elements
        .iter()
        .enumerate()
        .filter(|(i, _)| !group.at.contains(i))
        .map(|(_, e)| e.clone())
        .collect();
    out.splice(at..at, frames);
    out
}

/// The spread's photo frames as a free-form layout: rects as 0–1 of the spread's trim box
/// (frames wholly outside the bleed are left out, the rest clamped to it), the largest frame the
/// hero. `None` when there is no frame. Rotation is not kept.
pub fn saved_spec(spread: &Spread, preset: &Preset, id: &str) -> Option<LayoutSpec> {
    let size = preset.spread();
    let (bx, by) = (preset.bleed_mm / size.w, preset.bleed_mm / size.h);
    let mut slots: Vec<FreeSlot> = spread
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::Photo(f) => Some(f.rect),
            _ => None,
        })
        .filter_map(|r| {
            let x0 = (r.x / size.w).max(-bx);
            let y0 = (r.y / size.h).max(-by);
            let x1 = ((r.x + r.w) / size.w).min(1.0 + bx);
            let y1 = ((r.y + r.h) / size.h).min(1.0 + by);
            (x1 - x0 > 1e-3 && y1 - y0 > 1e-3).then_some(FreeSlot {
                x: x0,
                y: y0,
                w: x1 - x0,
                h: y1 - y0,
                hero: false,
            })
        })
        .collect();
    let area = |s: &FreeSlot| s.w * size.w * s.h * size.h;
    let hero = (0..slots.len())
        .max_by(|&a, &b| area(&slots[a]).total_cmp(&area(&slots[b])).then(b.cmp(&a)))?;
    slots[hero].hero = true;
    let fold = preset.fold_x().is_some_and(|fold| {
        let f = fold / size.w;
        slots.iter().any(|s| s.x + 1e-6 < f && f < s.x + s.w - 1e-6)
    });
    let scope = if preset.fold_x().is_some() {
        Scope::Spread
    } else {
        Scope::Page
    };
    Some(LayoutSpec {
        id: id.to_owned(),
        scope,
        layout: None,
        pages: None,
        free: Some(slots),
        fold,
        styles: Vec::new(),
    })
}

#[cfg(test)]
#[path = "spread_tests.rs"]
mod tests;
