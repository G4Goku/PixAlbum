//! The colour-consistency check: a photo clearly warmer, cooler, brighter or darker than the
//! others on its spread. Each frame is measured as it prints (crop, adjustments, look), drawn
//! small on its own by `album_render::render_frame_alone`, as its mean CIE Lab (D50).

use std::collections::HashMap;

use album_doc::{Album, Element, PhotoFrame};
use album_render::{Image, Images, render_frame_alone, rgba_pixels};
use serde::Serialize;
use specta::Type;

use crate::preflight::{Issue, Level, Problem};

/// A frame's mean L*, a*, b* and mean chroma over its opaque pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tone {
    pub l: f64,
    pub a: f64,
    pub b: f64,
    pub chroma: f64,
}

/// How a photo differs from the rest of its spread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ToneShift {
    Warmer,
    Cooler,
    Brighter,
    Darker,
}

impl ToneShift {
    pub fn word(self) -> &'static str {
        match self {
            ToneShift::Warmer => "warmer",
            ToneShift::Cooler => "cooler",
            ToneShift::Brighter => "brighter",
            ToneShift::Darker => "darker",
        }
    }
}

/// Tones by (spread index, element id).
pub type Tones = HashMap<(u32, u32), Tone>;

/// L* apart from the rest of the spread that counts as clearly brighter or darker.
pub const BRIGHTNESS_STEP: f64 = 22.0;
/// b* apart that counts as clearly warmer or cooler.
pub const WARMTH_STEP: f64 = 12.0;
/// Below this mean chroma a frame is black and white (a grey original) and has no warmth to
/// compare; frames set to black and white are left out too.
pub const COLOUR_CHROMA: f64 = 2.0;
/// The longer side a frame is measured at, in pixels.
const SIDE_PX: f64 = 96.0;

/// sRGB (8 bits) to linear light.
fn linear_table() -> [f64; 256] {
    std::array::from_fn(|i| {
        let v = i as f64 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    })
}

/// Lab (D50) of a linear sRGB colour, through the Bradford-adapted sRGB → XYZ D50 matrix.
fn lab_of(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let x = 0.436_074_7 * r + 0.385_064_9 * g + 0.143_080_4 * b;
    let y = 0.222_504_5 * r + 0.716_878_6 * g + 0.060_616_9 * b;
    let z = 0.013_932_2 * r + 0.097_104_5 * g + 0.714_173_3 * b;
    let f = |t: f64| {
        const D: f64 = 6.0 / 29.0;
        if t > D * D * D {
            t.cbrt()
        } else {
            t / (3.0 * D * D) + 4.0 / 29.0
        }
    };
    let (fx, fy, fz) = (f(x / 0.964_22), f(y), f(z / 0.825_21));
    (116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz))
}

/// The tone of an image's opaque pixels (alpha at least half), or None when it has none.
pub fn tone_of(image: &Image) -> Option<Tone> {
    let px = rgba_pixels(image)?;
    let lin = linear_table();
    let (mut sum, mut n) = ([0.0f64; 4], 0u32);
    for p in px.as_chunks::<4>().0.iter().filter(|p| p[3] >= 128) {
        let (l, a, b) = lab_of(lin[p[0] as usize], lin[p[1] as usize], lin[p[2] as usize]);
        sum[0] += l;
        sum[1] += a;
        sum[2] += b;
        sum[3] += a.hypot(b);
        n += 1;
    }
    (n > 0).then(|| {
        let n = f64::from(n);
        Tone {
            l: sum[0] / n,
            a: sum[1] / n,
            b: sum[2] / n,
            chroma: sum[3] / n,
        }
    })
}

/// The photo frames the check looks at: shown, with a photo.
fn frames(elements: &[Element]) -> impl Iterator<Item = &PhotoFrame> {
    elements.iter().filter_map(|e| match e {
        Element::Photo(f) if !f.hidden && f.photo.is_some() && f.rect.w > 0.0 && f.rect.h > 0.0 => {
            Some(f)
        }
        _ => None,
    })
}

/// The tones of the photo frames on the spreads with these ids (empty: every spread).
pub fn frame_tones(album: &Album, spreads: &[u32], images: &dyn Images) -> Tones {
    let mut tones = Tones::new();
    for (index, spread) in album.spreads.iter().enumerate() {
        if !spreads.is_empty() && !spreads.contains(&spread.id) {
            continue;
        }
        let shown: Vec<&PhotoFrame> = frames(&spread.elements).collect();
        if shown.len() < 2 {
            continue;
        }
        for f in shown {
            let px_per_mm = (SIDE_PX / f.rect.w.max(f.rect.h)) as f32;
            if let Some(tone) = render_frame_alone(f, px_per_mm, images).and_then(|i| tone_of(&i)) {
                tones.insert((index as u32, f.id), tone);
            }
        }
    }
    tones
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len() % 2 == 1 {
        values[mid]
    } else {
        (values[mid - 1] + values[mid]) / 2.0
    }
}

/// The frame (index into `frames`) furthest from the others by `value`, and how far (signed),
/// when that is more than `step`. Of two frames, the smaller one is named.
fn outlier(
    frames: &[(&PhotoFrame, Tone)],
    value: fn(&Tone) -> f64,
    step: f64,
) -> Option<(usize, f64)> {
    let gap = |i: usize| {
        let others = frames
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .map(|(_, (_, t))| value(t))
            .collect();
        value(&frames[i].1) - median(others)
    };
    let pick = if frames.len() == 2 {
        let area = |i: usize| frames[i].0.rect.w * frames[i].0.rect.h;
        usize::from(area(1) <= area(0))
    } else {
        (0..frames.len()).max_by(|&i, &j| gap(i).abs().total_cmp(&gap(j).abs()))?
    };
    let d = gap(pick);
    (d.abs() > step).then_some((pick, d))
}

/// Warnings for photos clearly out of tone with the rest of their spread, spread by spread, in
/// element order. A frame named for brightness is not named again for warmth.
pub fn consistency(album: &Album, tones: &Tones) -> Vec<Issue> {
    let mut issues = Vec::new();
    for (index, spread) in album.spreads.iter().enumerate() {
        let si = index as u32;
        let measured: Vec<(&PhotoFrame, Tone)> = frames(&spread.elements)
            .filter_map(|f| tones.get(&(si, f.id)).map(|t| (f, *t)))
            .collect();
        if measured.len() < 2 {
            continue;
        }
        let mut found: Vec<(u32, u32, ToneShift, f64)> = Vec::new();
        if let Some((i, d)) = outlier(&measured, |t| t.l, BRIGHTNESS_STEP) {
            let shift = if d > 0.0 {
                ToneShift::Brighter
            } else {
                ToneShift::Darker
            };
            found.push((measured[i].0.id, photo_of(measured[i].0), shift, d.abs()));
        }
        let colour: Vec<(&PhotoFrame, Tone)> = measured
            .iter()
            .copied()
            .filter(|(f, t)| {
                t.chroma >= COLOUR_CHROMA && !f.adjust.as_ref().is_some_and(|a| a.mono)
            })
            .collect();
        if colour.len() >= 2
            && let Some((i, d)) = outlier(&colour, |t| t.b, WARMTH_STEP)
            && found.iter().all(|f| f.0 != colour[i].0.id)
        {
            let shift = if d > 0.0 {
                ToneShift::Warmer
            } else {
                ToneShift::Cooler
            };
            found.push((colour[i].0.id, photo_of(colour[i].0), shift, d.abs()));
        }
        let order = |id: u32| spread.elements.iter().position(|e| e.id() == id);
        found.sort_by_key(|f| order(f.0));
        issues.extend(found.into_iter().map(|(element, photo, shift, by)| Issue {
            cover: false,
            level: Level::Warning,
            spread: Some(si),
            element: Some(element),
            photo: Some(photo),
            problem: Problem::Tone { shift, by },
        }));
    }
    issues
}

fn photo_of(f: &PhotoFrame) -> u32 {
    f.photo.as_ref().map_or(0, |p| p.id)
}

#[cfg(test)]
#[path = "tone_tests.rs"]
mod tests;
