//! Previews: decode a photo, shrink it, turn it upright, convert it to sRGB, and encode the
//! 2048 px preview and the 256 px grid thumbnail as JPEG. The original is opened read-only.
//! Export has its own full-resolution path (Step 6); this one is tuned for speed.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use fast_image_resize::images::Image;
use fast_image_resize::{FilterType, PixelType, ResizeAlg, ResizeOptions, Resizer};
use image::codecs::jpeg::JpegEncoder;
use image::metadata::Orientation;
use image::{DynamicImage, ExtendedColorType, ImageDecoder, ImageReader, RgbImage};
use moxcms::{ColorProfile, DataColorSpace, Layout, TransformOptions};

/// Long edge of the loupe preview, in pixels.
pub const PREVIEW_EDGE: u32 = 2048;
/// Long edge of the grid thumbnail, in pixels.
pub const THUMB_EDGE: u32 = 256;
const PREVIEW_QUALITY: u8 = 85;
const THUMB_QUALITY: u8 = 80;

/// The encoded preview and thumbnail, both upright and sRGB.
#[derive(Debug)]
pub struct Rendered {
    pub preview: Vec<u8>,
    pub thumb: Vec<u8>,
    /// Size of the preview, after orientation.
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("could not open the photo: {0}")]
    Io(#[from] std::io::Error),
    #[error("could not decode the photo: {0}")]
    Decode(String),
    #[error("could not make the preview: {0}")]
    Encode(String),
}

/// Renders the preview and thumbnail of the photo at `path`. `orientation` is its EXIF value
/// (1–8) as stored in the catalog.
pub fn render(path: &Path, orientation: u8) -> Result<Rendered, RenderError> {
    let (rgb, icc) = decode(path)?;
    let (w, h) = fit(rgb.width(), rgb.height(), PREVIEW_EDGE);
    let small = resize(rgb, w, h)?;
    let mut upright = DynamicImage::ImageRgb8(small);
    if let Some(o) = Orientation::from_exif(orientation) {
        upright.apply_orientation(o);
    }
    let mut preview = upright.into_rgb8();
    if let Some(icc) = icc {
        to_srgb(&mut preview, &icc);
    }
    let (tw, th) = fit(preview.width(), preview.height(), THUMB_EDGE);
    let (width, height) = preview.dimensions();
    let thumb = resize(preview.clone(), tw, th)?;
    Ok(Rendered {
        preview: encode(&preview, PREVIEW_QUALITY)?,
        thumb: encode(&thumb, THUMB_QUALITY)?,
        width,
        height,
    })
}

/// Full-size pixels as 8-bit RGB, plus the embedded ICC profile if any.
fn decode(path: &Path) -> Result<(RgbImage, Option<Vec<u8>>), RenderError> {
    let reader = ImageReader::new(BufReader::new(File::open(path)?)).with_guessed_format()?;
    let mut decoder = reader.into_decoder().map_err(decode_error)?;
    let icc = decoder.icc_profile().ok().flatten();
    let image = DynamicImage::from_decoder(decoder).map_err(decode_error)?;
    Ok((image.into_rgb8(), icc))
}

fn decode_error(err: image::ImageError) -> RenderError {
    RenderError::Decode(err.to_string())
}

/// The size that fits within `edge` × `edge`, keeping the aspect ratio. Never enlarges.
pub fn fit(width: u32, height: u32, edge: u32) -> (u32, u32) {
    let long = width.max(height);
    if long <= edge || long == 0 {
        return (width.max(1), height.max(1));
    }
    let scale = |side: u32| {
        ((u64::from(side) * u64::from(edge) + u64::from(long) / 2) / u64::from(long)).max(1) as u32
    };
    (scale(width), scale(height))
}

fn resize(src: RgbImage, width: u32, height: u32) -> Result<RgbImage, RenderError> {
    if src.dimensions() == (width, height) {
        return Ok(src);
    }
    let (sw, sh) = src.dimensions();
    let from = Image::from_vec_u8(sw, sh, src.into_raw(), PixelType::U8x3)
        .map_err(|e| RenderError::Encode(e.to_string()))?;
    let mut to = Image::new(width, height, PixelType::U8x3);
    let options = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3));
    Resizer::new()
        .resize(&from, &mut to, &options)
        .map_err(|e| RenderError::Encode(e.to_string()))?;
    RgbImage::from_raw(width, height, to.into_vec())
        .ok_or_else(|| RenderError::Encode("resized buffer has the wrong size".into()))
}

/// Converts pixels from the embedded profile to sRGB. Profiles that cannot be read, or that are
/// not RGB (a grey or CMYK profile on decoded RGB pixels), leave the pixels as they are.
/// Returns whether the pixels were converted.
pub fn to_srgb(rgb: &mut RgbImage, icc: &[u8]) -> bool {
    let Ok(source) = ColorProfile::new_from_slice(icc) else {
        return false;
    };
    if source.color_space != DataColorSpace::Rgb {
        return false;
    }
    let srgb = ColorProfile::new_srgb();
    let options = TransformOptions::default();
    let Ok(transform) = source.create_transform_8bit(Layout::Rgb, &srgb, Layout::Rgb, options)
    else {
        return false;
    };
    let mut out = vec![0u8; rgb.len()];
    if transform.transform(rgb.as_raw(), &mut out).is_err() {
        return false;
    }
    rgb.copy_from_slice(&out);
    true
}

fn encode(image: &RgbImage, quality: u8) -> Result<Vec<u8>, RenderError> {
    let mut out = Vec::with_capacity(image.len() / 8);
    JpegEncoder::new_with_quality(&mut out, quality)
        .encode(
            image.as_raw(),
            image.width(),
            image.height(),
            ExtendedColorType::Rgb8,
        )
        .map_err(|e| RenderError::Encode(e.to_string()))?;
    Ok(out)
}

#[cfg(test)]
#[path = "render_tests.rs"]
mod tests;
