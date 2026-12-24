//! Compositing a spread in bands on a half-float surface tagged with the working colour space.

use album_doc::Album;
use album_render::{Fonts, Images, draw_spread, spread_pixels};
use skia_safe::{AlphaType, Color, ColorSpace, ColorType, ImageInfo, surfaces};

use crate::Error;
use crate::layer::Device;
use crate::profiles::{ColorProfile, RgbSpace};

/// The space a spread is composited in: the output's RGB space for the built-in profiles, and
/// Adobe RGB-compatible when a lab's profile does the last step.
#[derive(Clone)]
pub struct Working {
    pub profile: ColorProfile,
    /// The same space as Skia knows it.
    pub space: ColorSpace,
}

impl Working {
    pub fn new(space: RgbSpace) -> Self {
        let skia = match space {
            RgbSpace::Srgb => ColorSpace::new_srgb(),
            _ => ColorSpace::new_icc(space.icc()).expect("Skia reads our built-in profiles"),
        };
        Self {
            profile: space.profile(),
            space: skia,
        }
    }

    /// The working space for exporting in `output`.
    pub fn for_output(output: &ColorProfile) -> Self {
        Self::new(output.builtin().unwrap_or(RgbSpace::AdobeRgb))
    }
}

/// Pixels a band is read out as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Readout {
    /// 8-bit RGBA in the working space: for 8-bit files when no conversion follows.
    Rgba8,
    /// 16-bit RGBA in the working space.
    Rgba16,
    /// Half floats, for Little CMS to convert to a lab profile.
    RgbaF16,
}

impl Readout {
    pub fn bytes_per_pixel(self) -> usize {
        match self {
            Readout::Rgba8 => 4,
            Readout::Rgba16 | Readout::RgbaF16 => 8,
        }
    }

    fn color_type(self) -> ColorType {
        match self {
            Readout::Rgba8 => ColorType::RGBA8888,
            Readout::Rgba16 => ColorType::R16G16B16A16UNorm,
            Readout::RgbaF16 => ColorType::RGBAF16,
        }
    }
}

/// How spread `index`'s pixels relate to millimetres at `px_per_mm`.
pub fn device(album: &Album, px_per_mm: f32) -> Device {
    let (w, h) = spread_pixels(album, px_per_mm);
    Device {
        px_per_mm: f64::from(px_per_mm),
        bleed_mm: album.preset.bleed_mm,
        width: w.max(0) as u32,
        height: h.max(0) as u32,
    }
}

/// Bytes a band's surface holds per pixel (RGBA half floats).
const SURFACE_BYTES: usize = 8;

/// Splits `height` rows of `width` pixels into bands whose surface stays within `max_bytes`:
/// `(top, rows)`, top to bottom.
pub fn bands(width: u32, height: u32, max_bytes: usize) -> Vec<(u32, u32)> {
    let row = (width as usize * SURFACE_BYTES).max(1);
    let rows = ((max_bytes / row).max(1)).min(height.max(1) as usize) as u32;
    (0..height)
        .step_by(rows as usize)
        .map(|top| (top, rows.min(height - top)))
        .collect()
}

/// A band of a spread, read out as `readout`, unpremultiplied (the spread is opaque).
pub struct Band {
    pub top: u32,
    pub rows: u32,
    pub pixels: Vec<u8>,
}

/// Composites rows `top..top + rows` of spread `index`: a white page, then the spread drawn by
/// `album-render` with its photo layers.
#[allow(clippy::too_many_arguments)]
pub fn render_band(
    album: &Album,
    index: usize,
    px_per_mm: f32,
    layers: &dyn Images,
    fonts: &Fonts,
    working: &Working,
    (top, rows): (u32, u32),
    readout: Readout,
) -> Result<Band, Error> {
    let (w, _) = spread_pixels(album, px_per_mm);
    let size = (w, rows as i32);
    let info = ImageInfo::new(
        size,
        ColorType::RGBAF16,
        AlphaType::Premul,
        Some(working.space.clone()),
    );
    let mut surface = surfaces::raster(&info, None, None)
        .ok_or(Error::Render(format!("no {w} × {rows} px surface")))?;
    let canvas = surface.canvas();
    canvas.clear(Color::WHITE);
    canvas.translate((0.0, -(top as f32)));
    draw_spread(canvas, album, index, px_per_mm, layers, fonts)
        .map_err(|e| Error::Render(e.to_string()))?;
    let out = ImageInfo::new(
        size,
        readout.color_type(),
        AlphaType::Unpremul,
        Some(working.space.clone()),
    );
    let row_bytes = w as usize * readout.bytes_per_pixel();
    let mut pixels = vec![0u8; row_bytes * rows as usize];
    if !surface.read_pixels(&out, &mut pixels, row_bytes, (0, 0)) {
        return Err(Error::Render("could not read the band".into()));
    }
    Ok(Band { top, rows, pixels })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_cover_every_row_within_the_budget() {
        let b = bands(10871, 3671, 64 << 20);
        assert_eq!(b.first().unwrap().0, 0);
        assert_eq!(b.iter().map(|(_, r)| r).sum::<u32>(), 3671);
        for w in b.windows(2) {
            assert_eq!(w[0].0 + w[0].1, w[1].0, "no gaps or overlaps");
        }
        assert!(b.iter().all(|(_, r)| *r as usize * 10871 * 8 <= 64 << 20));
        assert_eq!(bands(100, 50, usize::MAX), vec![(0, 50)]);
        assert_eq!(
            bands(100, 3, 1),
            vec![(0, 1), (1, 1), (2, 1)],
            "at least one row"
        );
    }

    #[test]
    fn working_spaces_match_their_profiles() {
        for space in RgbSpace::ALL {
            let w = Working::new(space);
            assert_eq!(w.profile.builtin(), Some(space));
            assert_eq!(w.space.is_srgb(), space == RgbSpace::Srgb);
        }
        let lab = ColorProfile::from_icc(RgbSpace::DisplayP3.icc().to_vec()).unwrap();
        assert_eq!(
            Working::for_output(&lab).profile.builtin(),
            Some(RgbSpace::DisplayP3)
        );
    }
}
