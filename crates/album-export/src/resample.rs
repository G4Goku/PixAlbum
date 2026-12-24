//! Making a photo layer: one Lanczos3 resample of the planned source rectangle, straight from
//! the original, then upright, then into the working colour space.

use fast_image_resize::images::{Image, ImageRef};
use fast_image_resize::{FilterType, PixelType, ResizeAlg, ResizeOptions, Resizer};

use crate::Error;
use crate::layer::{Area, LayerPlan};
use crate::profiles::Conversion;
use crate::source::{Buffer, Original, swaps_sides};

/// An upright RGBA photo layer (opaque), ready to draw.
#[derive(Debug)]
pub struct Layer {
    pub width: u32,
    pub height: u32,
    pub pixels: Buffer,
}

/// Makes the layer `plan` describes from `original` (stored as `orientation`, EXIF 1–8).
/// `to_working` converts from the photo's profile to the working space; `None` when they match.
/// It must convert RGBA in place, at the original's depth.
pub fn make_layer(
    original: &Original,
    orientation: u8,
    plan: &LayerPlan,
    to_working: Option<&Conversion>,
) -> Result<Layer, Error> {
    let o = if (1..=8).contains(&orientation) {
        orientation
    } else {
        1
    };
    let stored = to_stored(
        plan.src,
        o,
        f64::from(original.width),
        f64::from(original.height),
    );
    let (ow, oh) = if swaps_sides(o) {
        (plan.height, plan.width)
    } else {
        (plan.width, plan.height)
    };
    let rgb = if plan.resample {
        resize(original, stored, ow, oh)?
    } else {
        copy(original, stored, ow, oh)
    };
    let mut pixels = match &rgb {
        Buffer::U8(v) => Buffer::U8(upright(v, ow, oh, o, u8::MAX)),
        Buffer::U16(v) => Buffer::U16(upright(v, ow, oh, o, u16::MAX)),
    };
    if let Some(c) = to_working {
        c.apply_in_place(pixels.bytes_mut());
    }
    Ok(Layer {
        width: plan.width,
        height: plan.height,
        pixels,
    })
}

/// The rectangle of the stored (not yet upright) image that shows as `src` once upright.
pub fn to_stored(src: Area, orientation: u8, w: f64, h: f64) -> Area {
    let (u0, u1, v0, v1) = (src.x, src.x + src.w, src.y, src.y + src.h);
    let (x0, x1, y0, y1) = match orientation {
        2 => (w - u1, w - u0, v0, v1),
        3 => (w - u1, w - u0, h - v1, h - v0),
        4 => (u0, u1, h - v1, h - v0),
        5 => (v0, v1, u0, u1),
        6 => (v0, v1, h - u1, h - u0),
        7 => (w - v1, w - v0, h - u1, h - u0),
        8 => (w - v1, w - v0, u0, u1),
        _ => (u0, u1, v0, v1),
    };
    Area {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    }
}

fn resize(original: &Original, crop: Area, width: u32, height: u32) -> Result<Buffer, Error> {
    let kind = match original.pixels {
        Buffer::U8(_) => PixelType::U8x3,
        Buffer::U16(_) => PixelType::U16x3,
    };
    let from = ImageRef::new(
        original.width,
        original.height,
        original.pixels.bytes(),
        kind,
    )
    .map_err(|e| Error::Resize(e.to_string()))?;
    let mut to = Image::new(width, height, kind);
    let options = ResizeOptions::new()
        .resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3))
        .crop(crop.x, crop.y, crop.w, crop.h);
    Resizer::new()
        .resize(&from, &mut to, &options)
        .map_err(|e| Error::Resize(e.to_string()))?;
    let bytes = to.into_vec();
    Ok(match original.pixels {
        Buffer::U8(_) => Buffer::U8(bytes),
        Buffer::U16(_) => Buffer::U16(bytemuck::pod_collect_to_vec(&bytes)),
    })
}

/// Copies whole pixels: the rectangle is already on pixel boundaries.
fn copy(original: &Original, crop: Area, width: u32, height: u32) -> Buffer {
    fn rows<T: Copy>(src: &[T], stride: usize, x: usize, y: usize, w: usize, h: usize) -> Vec<T> {
        let mut out = Vec::with_capacity(w * h * 3);
        for row in y..y + h {
            let start = (row * stride + x) * 3;
            out.extend_from_slice(&src[start..start + w * 3]);
        }
        out
    }
    let (x, y) = (crop.x.round() as usize, crop.y.round() as usize);
    let (w, h, stride) = (width as usize, height as usize, original.width as usize);
    match &original.pixels {
        Buffer::U8(v) => Buffer::U8(rows(v, stride, x, y, w, h)),
        Buffer::U16(v) => Buffer::U16(rows(v, stride, x, y, w, h)),
    }
}

/// Turns stored RGB pixels (`w` × `h`) upright and adds an opaque alpha channel.
fn upright<T: Copy>(src: &[T], w: u32, h: u32, orientation: u8, opaque: T) -> Vec<T> {
    let (w, h) = (w as isize, h as isize);
    // Stored position of upright (u, v): x = x0 + xu·u + xv·v, y = y0 + yu·u + yv·v.
    let (x0, xu, xv, y0, yu, yv) = match orientation {
        2 => (w - 1, -1, 0, 0, 0, 1),
        3 => (w - 1, -1, 0, h - 1, 0, -1),
        4 => (0, 1, 0, h - 1, 0, -1),
        5 => (0, 0, 1, 0, 1, 0),
        6 => (0, 0, 1, h - 1, -1, 0),
        7 => (w - 1, 0, -1, h - 1, -1, 0),
        8 => (w - 1, 0, -1, 0, 1, 0),
        _ => (0, 1, 0, 0, 0, 1),
    };
    let (uw, uh) = if swaps_sides(orientation) {
        (h, w)
    } else {
        (w, h)
    };
    let (step_u, step_v) = (yu * w + xu, yv * w + xv);
    let mut out = Vec::with_capacity((uw * uh * 4) as usize);
    let mut row = y0 * w + x0;
    for _ in 0..uh {
        let mut at = row;
        for _ in 0..uw {
            let i = (at * 3) as usize;
            out.extend_from_slice(&[src[i], src[i + 1], src[i + 2], opaque]);
            at += step_u;
        }
        row += step_v;
    }
    out
}

#[cfg(test)]
#[path = "resample_tests.rs"]
mod tests;
