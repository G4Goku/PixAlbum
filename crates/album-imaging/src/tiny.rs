//! A photo shrunk to a few hundred pixels: enough for its colours, not for looking at.

use image::imageops::FilterType;

use crate::render::{RenderError, fit};

/// Width, then the rows of sRGB pixels of a cached JPEG, its longer side `edge` pixels.
pub fn tiny(jpeg: &[u8], edge: u32) -> Result<(u32, Vec<[u8; 3]>), RenderError> {
    let img = image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg)
        .map_err(|e| RenderError::Decode(e.to_string()))?
        .into_rgb8();
    let (w, h) = fit(img.width(), img.height(), edge);
    let small = image::imageops::resize(&img, w, h, FilterType::Triangle);
    Ok((w, small.pixels().map(|p| p.0).collect()))
}
