//! Social carousel slides: 4:5 pictures (1080 × 1350) for a post that swipes. A spread spans two
//! slides side by side, edge to edge, its middle (the fold) on the break between them, with plain
//! bands above and below; the cover's front board fills one slide. The studio's name, when given,
//! sits small in the bottom band of the slide it is drawn on.

use album_doc::Album;
use skia_safe::{Canvas, Color, Paint, Rect, Surface, surfaces};

use crate::proof_page::{marked, trimmed};
use crate::{Fonts, Image, Images, RenderError};

/// A slide's size in pixels: Instagram's 4:5 portrait.
pub const SLIDE: (u32, u32) = (1080, 1350);

/// Spread `index` as two slides, left and right; `studio` goes on the right one.
pub fn spread_slides(
    album: &Album,
    index: usize,
    images: &dyn Images,
    fonts: &Fonts,
    band: [u8; 3],
    studio: Option<&str>,
) -> Result<[Image; 2], RenderError> {
    let (sw, sh) = (SLIDE.0 * 2, SLIDE.1);
    let trim = album.preset.spread();
    let (w, h) = fit(trim.w, trim.h, sw, sh);
    let picture = trimmed(album, index, w, images, fonts)?.image_snapshot();
    // Whole pixels, so the picture is not resampled again and its middle is the break.
    let x = (sw - w) as f32 / 2.0;
    let y = ((sh - h) / 2) as f32;
    let bottom = y + picture.height() as f32;
    let mut out = Vec::with_capacity(2);
    for side in 0..2 {
        let mut slide = blank(band)?;
        let canvas = slide.canvas();
        canvas.draw_image(&picture, (x - (side * SLIDE.0) as f32, y), None);
        if side == 1
            && let Some(name) = studio
        {
            sign(canvas, bottom, name, fonts, band)?;
        }
        out.push(slide.image_snapshot());
    }
    let right = out.pop().ok_or(RenderError::Surface(0, 0))?;
    let left = out.pop().ok_or(RenderError::Surface(0, 0))?;
    Ok([left, right])
}

/// The cover's front board on one slide, or `None` without a cover.
pub fn cover_slide(
    album: &Album,
    images: &dyn Images,
    fonts: &Fonts,
    band: [u8; 3],
    studio: Option<&str>,
) -> Result<Option<Image>, RenderError> {
    let (Some(view), Some(cover)) = (album.cover_view(), album.cover_box()) else {
        return Ok(None);
    };
    let trim = view.preset.spread();
    let front = (trim.w - cover.front_x()).max(1.0);
    let (fw, fh) = fit(front, trim.h, SLIDE.0, SLIDE.1);
    let ppm = f64::from(fw) / front;
    let width = (trim.w * ppm).round() as u32;
    let picture = trimmed(&view, 0, width, images, fonts)?.image_snapshot();
    let mut slide = blank(band)?;
    let canvas = slide.canvas();
    let x = ((SLIDE.0 - fw) / 2) as f32;
    let y = ((SLIDE.1 - fh) / 2) as f32;
    let start = (cover.front_x() * ppm).round() as f32;
    canvas.save();
    canvas.clip_rect(Rect::from_xywh(x, y, fw as f32, fh as f32), None, None);
    canvas.draw_image(&picture, (x - start, y), None);
    canvas.restore();
    if let Some(name) = studio {
        sign(canvas, y + fh as f32, name, fonts, band)?;
    }
    Ok(Some(slide.image_snapshot()))
}

/// The largest `w` × `h` (in any unit) that fits `room_w` × `room_h` pixels: an even width, so
/// a picture centred on two slides breaks exactly at its middle.
fn fit(w: f64, h: f64, room_w: u32, room_h: u32) -> (u32, u32) {
    let scale = (f64::from(room_w) / w).min(f64::from(room_h) / h);
    let width = ((w * scale / 2.0).floor() * 2.0).clamp(2.0, f64::from(room_w)) as u32;
    let height = (h * f64::from(width) / w)
        .round()
        .clamp(1.0, f64::from(room_h)) as u32;
    (width, height)
}

fn blank(band: [u8; 3]) -> Result<Surface, RenderError> {
    let (w, h) = (SLIDE.0 as i32, SLIDE.1 as i32);
    let mut surface = surfaces::raster_n32_premul((w, h)).ok_or(RenderError::Surface(w, h))?;
    surface
        .canvas()
        .clear(Color::from_rgb(band[0], band[1], band[2]));
    Ok(surface)
}

/// The studio's name, small and centred in the band below the picture (whose bottom edge is
/// `bottom`), in a shade that reads on the band; in the picture's corner when the band is thin.
fn sign(
    canvas: &Canvas,
    bottom: f32,
    name: &str,
    fonts: &Fonts,
    band: [u8; 3],
) -> Result<(), RenderError> {
    let name = name.trim();
    if name.is_empty() {
        return Ok(());
    }
    let (w, h) = (SLIDE.0 as f32, SLIDE.1 as f32);
    let size = 26.0;
    let mut font = fonts
        .label_font(size)
        .ok_or_else(|| RenderError::Font("no font for the studio's name".into()))?;
    let (mut advance, _) = font.measure_str(name, None);
    if advance > w * 0.8 {
        font.set_size(size * w * 0.8 / advance);
        advance = font.measure_str(name, None).0;
    }
    let (_, bounds) = font.measure_str(name, None);
    let room = h - bottom;
    if room < font.size() * 2.4 {
        let margin = font.size() * 0.9;
        let at = (w - margin - advance, bottom - margin);
        marked(canvas, name, at, &font, font.size() * 0.08, 0.75);
        return Ok(());
    }
    let light =
        0.2126 * f32::from(band[0]) + 0.7152 * f32::from(band[1]) + 0.0722 * f32::from(band[2]);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(if light > 128.0 {
        Color::from_argb(150, 0, 0, 0)
    } else {
        Color::from_argb(190, 255, 255, 255)
    });
    let at = ((w - advance) / 2.0, bottom + room / 2.0 - bounds.center_y());
    canvas.draw_str(name, at, &font, &paint);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::fit;

    #[test]
    fn a_spread_fits_two_slides_with_an_even_width() {
        // A 2:1 spread (12 × 12 in book) fills the width.
        assert_eq!(fit(609.6, 304.8, 2160, 1350), (2160, 1080));
        // A tall spread (8 × 10 in book, 1.6:1) fills both ways.
        assert_eq!(fit(406.4, 254.0, 2160, 1350), (2160, 1350));
        // Taller still: full height, side bands, the width kept even.
        let (w, h) = fit(300.0, 254.0, 2160, 1350);
        assert_eq!((w % 2, h), (0, 1350));
        assert!(w < 2160);
    }
}
