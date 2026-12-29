//! Pages of a client proof: a spread cut to its trim (the client sees the page as it is bound,
//! not the bleed), with a light diagonal "PROOF" across it and the studio's name in a corner.
//! The marks use the bundled sans, so a proof looks the same from every machine.

use album_doc::Album;
use skia_safe::{Canvas, Color, Font, Paint, PaintStyle, Surface, surfaces};

use crate::{Fonts, Image, Images, RenderError, draw_spread};

/// The word across every proof page.
pub const PROOF_WORD: &str = "PROOF";

/// Spread `index` trimmed, `width` pixels across, with the proof marks.
pub fn render_proof_page(
    album: &Album,
    index: usize,
    width: u32,
    images: &dyn Images,
    fonts: &Fonts,
    studio: Option<&str>,
) -> Result<Image, RenderError> {
    let mut surface = trimmed(album, index, width, images, fonts)?;
    let (w, h) = (surface.width() as f32, surface.height() as f32);
    watermark(surface.canvas(), w, h, studio, fonts)?;
    Ok(surface.image_snapshot())
}

/// Spread `index` trimmed, `width` pixels across, with no marks: as a proof showed it, for
/// comparing then and now.
pub fn render_trimmed(
    album: &Album,
    index: usize,
    width: u32,
    images: &dyn Images,
    fonts: &Fonts,
) -> Result<Image, RenderError> {
    Ok(trimmed(album, index, width, images, fonts)?.image_snapshot())
}

pub(crate) fn trimmed(
    album: &Album,
    index: usize,
    width: u32,
    images: &dyn Images,
    fonts: &Fonts,
) -> Result<Surface, RenderError> {
    let trim = album.preset.spread();
    let ppm = width as f32 / trim.w as f32;
    let (w, h) = (width as i32, (trim.h as f32 * ppm).round().max(1.0) as i32);
    let mut surface = surfaces::raster_n32_premul((w, h)).ok_or(RenderError::Surface(w, h))?;
    let canvas = surface.canvas();
    canvas.clear(Color::WHITE);
    let bleed = album.preset.bleed_mm as f32 * ppm;
    canvas.save();
    canvas.translate((-bleed, -bleed));
    let drawn = draw_spread(canvas, album, index, ppm, images, fonts);
    canvas.restore();
    drawn?;
    Ok(surface)
}

/// Draws "PROOF" along the diagonal of a `w` × `h` picture and, when given, the studio's name
/// in its bottom-right corner: white, partly see-through, with a faint dark edge so they read
/// on light and dark photos alike. Fails without fonts: a proof is never left unmarked.
pub fn watermark(
    canvas: &Canvas,
    w: f32,
    h: f32,
    studio: Option<&str>,
    fonts: &Fonts,
) -> Result<(), RenderError> {
    let no_font = || RenderError::Font("no font for the proof marks".into());
    let mut font = fonts.label_font(100.0).ok_or_else(no_font)?;
    let diagonal = w.hypot(h);
    let (advance, _) = font.measure_str(PROOF_WORD, None);
    // The word spans about 40% of the diagonal, and never more than the picture is tall.
    let size = (100.0 * diagonal * 0.4 / advance.max(1.0)).min(h * 0.9);
    font.set_size(size);
    let (advance, bounds) = font.measure_str(PROOF_WORD, None);
    canvas.save();
    canvas.translate((w / 2.0, h / 2.0));
    canvas.rotate(-(h / w).atan().to_degrees(), None);
    let at = (-advance / 2.0, -bounds.center_y());
    marked(canvas, PROOF_WORD, at, &font, size * 0.02, 0.22);
    canvas.restore();

    if let Some(name) = studio.map(str::trim).filter(|s| !s.is_empty()) {
        let size = (h * 0.028).max(11.0);
        let mut font = fonts.label_font(size).ok_or_else(no_font)?;
        let (mut advance, _) = font.measure_str(name, None);
        let margin = size * 0.9;
        // A long name is made smaller to fit half the width.
        if advance > w * 0.5 {
            font.set_size(size * w * 0.5 / advance);
            advance = font.measure_str(name, None).0;
        }
        let at = (w - margin - advance, h - margin);
        marked(canvas, name, at, &font, font.size() * 0.08, 0.6);
    }
    Ok(())
}

/// `text` at `at` (its baseline's start): a dark edge `edge` px wide, then the white fill.
pub(crate) fn marked(
    canvas: &Canvas,
    text: &str,
    at: (f32, f32),
    font: &Font,
    edge: f32,
    alpha: f32,
) {
    let mut stroke = Paint::default();
    stroke.set_anti_alias(true);
    stroke.set_style(PaintStyle::Stroke);
    stroke.set_stroke_width(edge.max(1.0));
    stroke.set_color(Color::from_argb((alpha * 0.5 * 255.0) as u8, 0, 0, 0));
    canvas.draw_str(text, at, font, &stroke);
    let mut fill = Paint::default();
    fill.set_anti_alias(true);
    fill.set_color(Color::from_argb((alpha * 255.0) as u8, 255, 255, 255));
    canvas.draw_str(text, at, font, &fill);
}
