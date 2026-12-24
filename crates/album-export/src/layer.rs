//! Where a photo layer comes from and where it lands: the maths behind "resample once".
//!
//! A frame that is not rotated gets a layer exactly the size of the device pixels it covers,
//! placed on whole pixels, so drawing it is a copy. A rotated frame gets a layer of at most twice
//! the device resolution, drawn with a cubic resampler.

use album_doc::{Crop, Rect};
use album_render::photo_placement;

/// How the spread maps to output pixels: `px = (mm + bleed) × px_per_mm`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Device {
    pub px_per_mm: f64,
    pub bleed_mm: f64,
    /// The whole spread with bleed, in pixels.
    pub width: u32,
    pub height: u32,
}

/// A rectangle in pixels or millimetres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// A photo layer to make.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerPlan {
    /// Source rectangle in the upright photo's pixels (fractional).
    pub src: Area,
    /// The layer's size in pixels.
    pub width: u32,
    pub height: u32,
    /// Where the layer draws, in millimetres from the area's top-left (before rotation).
    pub dst: Area,
    /// Lands 1:1 on whole device pixels (draw with nearest sampling); otherwise cubic.
    pub exact: bool,
    /// Whether the source needs resampling; if not, `src` is whole pixels to copy.
    pub resample: bool,
}

/// Rotations closer than this to a whole turn count as none.
const STRAIGHT: f64 = 1e-6;

/// Plans the layer for a photo of `photo` upright pixels shown in `area` (page mm: a frame's
/// rectangle, or the bleed box for a background) turned by `rotation` degrees, with `crop`.
pub fn plan(
    device: &Device,
    area: Rect,
    rotation: f64,
    crop: Crop,
    photo: (u32, u32),
) -> Option<LayerPlan> {
    let (iw, ih) = (f64::from(photo.0), f64::from(photo.1));
    if !(iw > 0.0 && ih > 0.0 && area.w > 0.0 && area.h > 0.0 && device.px_per_mm > 0.0) {
        return None;
    }
    let turn = rotation.rem_euclid(360.0);
    if turn < STRAIGHT || 360.0 - turn < STRAIGHT {
        straight(device, area, crop, iw, ih)
    } else {
        rotated(device, area, crop, iw, ih)
    }
}

fn straight(device: &Device, area: Rect, crop: Crop, iw: f64, ih: f64) -> Option<LayerPlan> {
    let s = device.px_per_mm;
    let p = photo_placement(iw, ih, area.w, area.h, crop);
    // The frame and the placed photo, in device pixels.
    let (fx0, fy0) = (
        (area.x + device.bleed_mm) * s,
        (area.y + device.bleed_mm) * s,
    );
    let (fx1, fy1) = (fx0 + area.w * s, fy0 + area.h * s);
    let (px0, py0) = (fx0 + p.x * s, fy0 + p.y * s);
    let (px1, py1) = (px0 + p.w * s, py0 + p.h * s);
    // Every pixel the frame touches, but no further than the photo's own (rounded) edge, and
    // only what is on the spread.
    let x0 = fx0.floor().max(px0.round()).max(0.0);
    let y0 = fy0.floor().max(py0.round()).max(0.0);
    let x1 = fx1.ceil().min(px1.round()).min(f64::from(device.width));
    let y1 = fy1.ceil().min(py1.round()).min(f64::from(device.height));
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let (kx, ky) = (iw / (px1 - px0), ih / (py1 - py0));
    let sx0 = ((x0 - px0) * kx).clamp(0.0, iw);
    let sy0 = ((y0 - py0) * ky).clamp(0.0, ih);
    let sx1 = ((x1 - px0) * kx).clamp(0.0, iw);
    let sy1 = ((y1 - py0) * ky).clamp(0.0, ih);
    Some(LayerPlan {
        src: Area {
            x: sx0,
            y: sy0,
            w: sx1 - sx0,
            h: sy1 - sy0,
        },
        width: (x1 - x0) as u32,
        height: (y1 - y0) as u32,
        dst: Area {
            x: x0 / s - device.bleed_mm - area.x,
            y: y0 / s - device.bleed_mm - area.y,
            w: (x1 - x0) / s,
            h: (y1 - y0) / s,
        },
        exact: true,
        resample: true,
    })
}

fn rotated(device: &Device, area: Rect, crop: Crop, iw: f64, ih: f64) -> Option<LayerPlan> {
    let s = device.px_per_mm;
    let p = photo_placement(iw, ih, area.w, area.h, crop);
    // The visible part, in the frame's own millimetres.
    let (vx0, vy0) = (p.x.max(0.0), p.y.max(0.0));
    let (vx1, vy1) = ((p.x + p.w).min(area.w), (p.y + p.h).min(area.h));
    if vx1 <= vx0 || vy1 <= vy0 {
        return None;
    }
    let (kx, ky) = (iw / p.w, ih / p.h);
    let src = Area {
        x: (vx0 - p.x) * kx,
        y: (vy0 - p.y) * ky,
        w: (vx1 - vx0) * kx,
        h: (vy1 - vy0) * ky,
    };
    let (tw, th) = ((vx1 - vx0) * s, (vy1 - vy0) * s);
    if src.w > 2.0 * tw && src.h > 2.0 * th {
        // Pre-scale to twice the device resolution; the cubic draw does the rest.
        return Some(LayerPlan {
            src,
            width: (2.0 * tw).ceil().max(1.0) as u32,
            height: (2.0 * th).ceil().max(1.0) as u32,
            dst: Area {
                x: vx0,
                y: vy0,
                w: vx1 - vx0,
                h: vy1 - vy0,
            },
            exact: false,
            resample: true,
        });
    }
    // Not much more detail than the print needs: copy whole source pixels, resample only once,
    // when drawing.
    let (sx0, sy0) = (src.x.floor().max(0.0), src.y.floor().max(0.0));
    let (sx1, sy1) = (
        (src.x + src.w).ceil().min(iw),
        (src.y + src.h).ceil().min(ih),
    );
    Some(LayerPlan {
        src: Area {
            x: sx0,
            y: sy0,
            w: sx1 - sx0,
            h: sy1 - sy0,
        },
        width: (sx1 - sx0) as u32,
        height: (sy1 - sy0) as u32,
        dst: Area {
            x: p.x + sx0 / kx,
            y: p.y + sy0 / ky,
            w: (sx1 - sx0) / kx,
            h: (sy1 - sy0) / ky,
        },
        exact: false,
        resample: false,
    })
}

/// Effective resolution of a photo in a frame: upright source pixels per inch of print, the
/// lower of the two axes. Crops and zooms count; layers do not change it.
pub fn effective_ppi(area: Rect, crop: Crop, photo: (u32, u32)) -> f64 {
    let (iw, ih) = (f64::from(photo.0), f64::from(photo.1));
    let p = photo_placement(iw, ih, area.w, area.h, crop);
    if p.w <= 0.0 || p.h <= 0.0 {
        return 0.0;
    }
    (iw / p.w).min(ih / p.h) * 25.4
}

#[cfg(test)]
#[path = "layer_tests.rs"]
mod tests;
