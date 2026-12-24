//! Smart crops: which part of a photo shows in a frame. Frames are always filled (zoom 1, so no
//! print resolution is lost); only the crop centre moves. With faces, every face stays inside the
//! frame's safe part and out of the gutter where the photo's shape allows; without faces the
//! crop is centred, lifted a little toward the top of tall photos.

use album_doc::Crop;

/// A region of the upright photo, 0–1 across and down: a face, or anything to keep in view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Region {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// A rectangle in the frame's own millimetres (origin at its top-left).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

/// Where a crop must keep faces: inside `safe`, and clear of the `band` across the frame (the
/// gutter, when the frame reaches it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Keep {
    pub safe: Area,
    pub band: Option<(f64, f64)>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CropChoice {
    pub crop: Crop,
    /// Faces not wholly inside the safe part of the frame.
    pub cut: usize,
    /// Faces touching the gutter band.
    pub in_gutter: usize,
    /// Share of the photo hidden by the crop, 0–1.
    pub loss: f64,
    /// Print resolution in pixels per inch.
    pub ppi: f64,
}

/// The photo's rectangle in frame millimetres: the same steps as `album_render::photo_placement`
/// and the editor's `placement.ts` (all three are tested on `fixtures/render/crop-cases.json`).
pub fn placement(iw: f64, ih: f64, fw: f64, fh: f64, crop: Crop) -> [f64; 4] {
    if !(iw > 0.0 && ih > 0.0 && fw > 0.0 && fh > 0.0) {
        return [0.0, 0.0, fw.max(0.0), fh.max(0.0)];
    }
    let scale = (fw / iw).max(fh / ih) * crop.zoom;
    let (w, h) = (iw * scale, ih * scale);
    let axis = |frame: f64, size: f64, centre: f64| {
        if size <= frame {
            (frame - size) / 2.0
        } else {
            (frame / 2.0 - centre * size).clamp(frame - size, 0.0)
        }
    };
    [axis(fw, w, crop.cx), axis(fh, h, crop.cy), w, h]
}

/// Room kept around a face: above for hair, below for the chin, a little at the sides.
fn with_headroom(f: &Region) -> Region {
    let (up, down, side) = (0.45 * f.h, 0.25 * f.h, 0.15 * f.w);
    let x = (f.x - side).max(0.0);
    let y = (f.y - up).max(0.0);
    Region {
        x,
        y,
        w: (f.x + f.w + side).min(1.0) - x,
        h: (f.y + f.h + down).min(1.0) - y,
    }
}

/// The crop that fills a `fw` × `fh` mm frame with an `iw` × `ih` px photo.
pub fn smart_crop(iw: f64, ih: f64, fw: f64, fh: f64, faces: &[Region], keep: &Keep) -> CropChoice {
    let wide = iw / ih > fw / fh;
    // The share of the photo's width (or height) the frame shows; only that axis can move.
    let shown = if wide {
        (fw / fh) / (iw / ih)
    } else {
        (iw / ih) / (fw / fh)
    };
    let preferred = if faces.is_empty() {
        if wide { 0.5 } else { 0.5 - 0.2 * (1.0 - shown) }
    } else {
        let (lo, hi) = faces
            .iter()
            .map(with_headroom)
            .fold((1.0f64, 0.0f64), |(lo, hi), f| {
                let (a, b) = if wide {
                    (f.x, f.x + f.w)
                } else {
                    (f.y, f.y + f.h)
                };
                (lo.min(a), hi.max(b))
            });
        // Across: centred on the faces. Down: faces at 40 % of the frame's height.
        if wide {
            (lo + hi) / 2.0
        } else {
            (lo + hi) / 2.0 + 0.1 * shown
        }
    };
    let crop_at = |c: f64| {
        let c = c.clamp(0.0, 1.0);
        if wide {
            Crop {
                cx: c,
                cy: 0.5,
                zoom: 1.0,
            }
        } else {
            Crop {
                cx: 0.5,
                cy: c,
                zoom: 1.0,
            }
        }
    };
    let mut candidates = vec![preferred];
    if !faces.is_empty() {
        // Crop centres that put a face's edge on an edge of the safe area or the band.
        let [_, _, pw, ph] = placement(iw, ih, fw, fh, Crop::default());
        let (frame, size) = if wide { (fw, pw) } else { (fh, ph) };
        let (s0, s1) = if wide {
            (keep.safe.x0, keep.safe.x1)
        } else {
            (keep.safe.y0, keep.safe.y1)
        };
        let mut edges = vec![s0, s1];
        if wide && let Some((b0, b1)) = keep.band {
            edges.extend([b0, b1]);
        }
        for f in faces {
            let (a, b) = if wide {
                (f.x, f.x + f.w)
            } else {
                (f.y, f.y + f.h)
            };
            for e in &edges {
                for at in [a, b] {
                    // The photo's offset that puts `at` on edge `e`, as a crop centre.
                    let offset = e - at * size;
                    candidates.push((frame / 2.0 - offset) / size);
                }
            }
        }
    }
    let mut best: Option<(CropChoice, (usize, usize, f64))> = None;
    for c in candidates {
        let choice = judge(iw, ih, fw, fh, crop_at(c), faces, keep);
        let key = (
            choice.cut,
            choice.in_gutter,
            (c.clamp(0.0, 1.0) - preferred).abs(),
        );
        if best.as_ref().is_none_or(|(_, k)| key < *k) {
            best = Some((choice, key));
        }
    }
    best.expect("at least the preferred crop").0
}

/// Faces cut and in the gutter, crop loss and PPI for one crop.
pub fn judge(
    iw: f64,
    ih: f64,
    fw: f64,
    fh: f64,
    crop: Crop,
    faces: &[Region],
    keep: &Keep,
) -> CropChoice {
    const EPS: f64 = 1e-6;
    let [px, py, pw, ph] = placement(iw, ih, fw, fh, crop);
    let mut cut = 0;
    let mut in_gutter = 0;
    for f in faces {
        let (x0, x1) = (px + f.x * pw, px + (f.x + f.w) * pw);
        let (y0, y1) = (py + f.y * ph, py + (f.y + f.h) * ph);
        let s = keep.safe;
        if x0 < s.x0 - EPS || x1 > s.x1 + EPS || y0 < s.y0 - EPS || y1 > s.y1 + EPS {
            cut += 1;
        }
        if let Some((b0, b1)) = keep.band
            && x0 < b1 - EPS
            && x1 > b0 + EPS
        {
            in_gutter += 1;
        }
    }
    let shown = (fw.min(pw) * fh.min(ph)) / (pw * ph);
    CropChoice {
        crop,
        cut,
        in_gutter,
        loss: (1.0 - shown).clamp(0.0, 1.0),
        ppi: if pw > 0.0 { iw / pw * 25.4 } else { 0.0 },
    }
}

#[cfg(test)]
#[path = "crop_tests.rs"]
mod tests;
