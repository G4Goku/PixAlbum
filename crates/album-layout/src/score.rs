//! Ranks layouts for a group of photos: which photo goes in which slot, its smart crop, and a
//! score out of 100 with the reasons for every point taken off (shown in the UI and over MCP).

use album_doc::Preset;

use crate::crop::{Area, CropChoice, Keep, Region, placement, smart_crop};
use crate::geometry::{SlotRect, signature};
use crate::style::Tokens;
use crate::template::{Layout, Role};
use crate::{Fit, Parts};

/// What choosing a layout needs to know about a photo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PhotoInfo {
    /// Pixels, upright (after the EXIF orientation).
    pub width: u32,
    pub height: u32,
    /// Faces, empty until face detection arrives (Step 8).
    pub faces: Vec<Region>,
    /// 0–5 stars.
    pub rating: u8,
    pub pick: bool,
    /// The photo checks' keep score (0–100); None until the photo is checked.
    pub keep: Option<u8>,
    /// The burst it belongs to (the id of the burst's best photo); None outside a burst.
    pub burst: Option<u32>,
}

impl PhotoInfo {
    fn aspect(&self) -> f64 {
        f64::from(self.width.max(1)) / f64::from(self.height.max(1))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Crop,
    FacesCut,
    FacesInGutter,
    Resolution,
    Balance,
    Shape,
    Repeat,
    Bleed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Reason {
    pub why: Why,
    /// Points taken off.
    pub cost: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ranked<'a> {
    pub layout: &'a Layout,
    pub slots: Vec<SlotRect>,
    /// The photo (an index into the group) in each slot.
    pub photos: Vec<usize>,
    pub crops: Vec<CropChoice>,
    /// Where each slot's photo lands, as fractions of the slot: x, y, width, height.
    pub images: Vec<[f64; 4]>,
    /// 100 less the reasons' costs.
    pub score: f64,
    /// Costliest first.
    pub reasons: Vec<Reason>,
}

/// The fits that hold exactly this many photos, scored, best first. Layouts that would print a
/// photo below half the preset's DPI are left out. `recent` holds the layout ids of the spreads
/// just before, nearest first.
pub fn rank<'a>(
    fits: &[Fit<'a>],
    photos: &[PhotoInfo],
    preset: &Preset,
    tokens: &Tokens,
    recent: &[&str],
) -> Vec<Ranked<'a>> {
    let mut out: Vec<_> = fits
        .iter()
        .filter(|f| f.layout.photos == photos.len())
        .filter_map(|f| score(f, photos, preset, tokens, recent))
        .collect();
    out.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.layout.id.cmp(&b.layout.id))
    });
    out
}

/// One layout for one group (as many photos as it has slots), or None when a photo would print
/// below half the preset's DPI.
pub fn score<'a>(
    fit: &Fit<'a>,
    photos: &[PhotoInfo],
    preset: &Preset,
    tokens: &Tokens,
    recent: &[&str],
) -> Option<Ranked<'a>> {
    if fit.slots.len() != photos.len() {
        return None;
    }
    score_with(
        fit,
        photos,
        preset,
        tokens,
        recent,
        assign(&fit.slots, photos),
    )
}

/// `score` with the photos already in their slots: `order[k]` is slot k's photo, an index into
/// `photos`. None when the counts differ or a photo would print below half the DPI.
pub fn score_with<'a>(
    fit: &Fit<'a>,
    photos: &[PhotoInfo],
    preset: &Preset,
    tokens: &Tokens,
    recent: &[&str],
    order: Vec<usize>,
) -> Option<Ranked<'a>> {
    let slots = &fit.slots;
    if slots.len() != photos.len()
        || order.len() != slots.len()
        || order.iter().any(|&i| i >= photos.len())
    {
        return None;
    }
    let crops: Vec<CropChoice> = slots
        .iter()
        .zip(&order)
        .map(|(s, &i)| {
            let p = &photos[i];
            let (fw, fh) = (s.rect.w, s.rect.h);
            let (w, h) = (f64::from(p.width), f64::from(p.height));
            smart_crop(w, h, fw, fh, &p.faces, &keep(s, preset))
        })
        .collect();
    let images: Vec<[f64; 4]> = slots
        .iter()
        .zip(&order)
        .zip(&crops)
        .map(|((s, &i), c)| {
            let p = &photos[i];
            let (fw, fh) = (s.rect.w, s.rect.h);
            let [x, y, w, h] = placement(f64::from(p.width), f64::from(p.height), fw, fh, c.crop);
            [x / fw, y / fh, w / fw, h / fh]
        })
        .collect();
    let dpi = f64::from(preset.dpi);
    let ppi = crops.iter().map(|c| c.ppi).fold(f64::INFINITY, f64::min);
    if ppi < dpi / 2.0 {
        return None;
    }

    let mut reasons = Vec::new();
    let mut add = |why: Why, cost: f64, text: String| {
        if cost >= 0.5 {
            reasons.push(Reason { why, cost, text });
        }
    };
    let n = crops.len() as f64;
    let loss = crops.iter().map(|c| c.loss).sum::<f64>() / n;
    add(
        Why::Crop,
        30.0 * loss,
        format!("crops {:.0} % of the photos", 100.0 * loss),
    );
    let cut: usize = crops.iter().map(|c| c.cut).sum();
    add(
        Why::FacesCut,
        40.0 * cut as f64,
        format!("cuts {}", faces(cut)),
    );
    let gutter: usize = crops.iter().map(|c| c.in_gutter).sum();
    add(
        Why::FacesInGutter,
        25.0 * gutter as f64,
        format!("puts {} in the gutter", faces(gutter)),
    );
    if ppi < dpi {
        add(
            Why::Resolution,
            30.0 * (1.0 - ppi / dpi),
            format!("prints at {ppi:.0} PPI ({dpi:.0} wanted)"),
        );
    }
    if let (Some(fold), Parts::Pages(_)) = (preset.fold_x(), &fit.layout.parts) {
        let area = |left: bool| -> f64 {
            slots
                .iter()
                .filter(|s| (s.rect.x + s.rect.w / 2.0 < fold) == left)
                .map(|s| s.rect.w * s.rect.h)
                .sum()
        };
        let (l, r) = (area(true), area(false));
        let side = if l > r { "left" } else { "right" };
        add(
            Why::Balance,
            6.0 * (l - r).abs() / (l + r),
            format!("heavier on the {side} page"),
        );
    }
    let shapes = signature(slots);
    let changed = shapes
        .chars()
        .zip(&order)
        .filter(|&(slot, &i)| slot != shape(photos[i].aspect()))
        .count();
    let photos_word = if changed == 1 {
        "photo changes"
    } else {
        "photos change"
    };
    add(
        Why::Shape,
        3.0 * changed as f64,
        format!("{changed} {photos_word} shape"),
    );
    let id = fit.layout.id.as_str();
    if recent.first() == Some(&id) {
        add(Why::Repeat, 15.0, "same layout as the spread before".into());
    } else if recent.contains(&id) {
        add(Why::Repeat, 8.0, "used on a recent spread".into());
    }
    if slots.iter().any(|s| s.bleeds) {
        add(
            Why::Bleed,
            8.0 * (1.0 - tokens.bleed),
            "more bleed than the style likes".into(),
        );
    } else {
        add(
            Why::Bleed,
            4.0 * tokens.bleed,
            "less bleed than the style likes".into(),
        );
    }
    reasons.sort_by(|a, b| b.cost.total_cmp(&a.cost));
    let score = 100.0 - reasons.iter().map(|r| r.cost).sum::<f64>();
    Some(Ranked {
        layout: fit.layout,
        slots: slots.clone(),
        photos: order,
        images,
        crops,
        score,
        reasons,
    })
}

fn faces(n: usize) -> String {
    if n == 1 {
        "1 face".into()
    } else {
        format!("{n} faces")
    }
}

fn shape(aspect: f64) -> char {
    if aspect > 1.15 {
        'L'
    } else if aspect < 0.87 {
        'P'
    } else {
        'S'
    }
}

/// Where faces must stay in this slot: inside the spread's safe area (bled edges are trimmed),
/// clear of the gutter on two-page spreads.
fn keep(s: &SlotRect, preset: &Preset) -> Keep {
    let r = s.rect;
    let spread = preset.spread();
    let m = preset.safe_mm;
    let safe = Area {
        x0: (m - r.x).max(0.0),
        y0: (m - r.y).max(0.0),
        x1: (spread.w - m - r.x).min(r.w),
        y1: (spread.h - m - r.y).min(r.h),
    };
    let safe = if safe.x1 > safe.x0 && safe.y1 > safe.y0 {
        safe
    } else {
        Area {
            x0: 0.0,
            y0: 0.0,
            x1: r.w,
            y1: r.h,
        }
    };
    let band = preset.fold_x().and_then(|fold| {
        let (b0, b1) = (fold - preset.gutter_mm - r.x, fold + preset.gutter_mm - r.x);
        (b1 > 0.0 && b0 < r.w).then_some((b0, b1))
    });
    Keep { safe, band }
}

/// The photo for each slot. Hero slots, largest first, take the best photos (picks, then stars,
/// then the closest shape); the rest pair photos and slots by shape, closest first.
pub fn assign(slots: &[SlotRect], photos: &[PhotoInfo]) -> Vec<usize> {
    let cost = |s: &SlotRect, p: &PhotoInfo| (p.aspect() / (s.rect.w / s.rect.h)).ln().abs();
    let mut order = vec![usize::MAX; slots.len()];
    let mut used = vec![false; photos.len()];
    let mut heroes: Vec<usize> = (0..slots.len())
        .filter(|&i| slots[i].role == Role::Hero)
        .collect();
    heroes.sort_by(|&a, &b| {
        let area = |i: usize| slots[i].rect.w * slots[i].rect.h;
        area(b).total_cmp(&area(a)).then(a.cmp(&b))
    });
    for s in heroes {
        let best = (0..photos.len()).filter(|&i| !used[i]).min_by(|&a, &b| {
            let (pa, pb) = (&photos[a], &photos[b]);
            (pb.pick, pb.rating)
                .cmp(&(pa.pick, pa.rating))
                .then(cost(&slots[s], pa).total_cmp(&cost(&slots[s], pb)))
                .then(a.cmp(&b))
        });
        if let Some(p) = best {
            order[s] = p;
            used[p] = true;
        }
    }
    let mut pairs: Vec<(f64, usize, usize)> = (0..slots.len())
        .filter(|&s| order[s] == usize::MAX)
        .flat_map(|s| (0..photos.len()).filter(|&p| !used[p]).map(move |p| (s, p)))
        .map(|(s, p)| (cost(&slots[s], &photos[p]), s, p))
        .collect();
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    for (_, s, p) in pairs {
        if order[s] == usize::MAX && !used[p] {
            order[s] = p;
            used[p] = true;
        }
    }
    order
}

#[cfg(test)]
#[path = "score_tests.rs"]
mod tests;
