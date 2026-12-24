//! Contact sheets for Claude Code's `view`: spreads drawn small under their numbers, or photos
//! in a grid, each photo tagged with its id. One image, at most 1568 px a side and about
//! 1.15 megapixels: what Claude reads without scaling it down, so the tags stay legible.

use album_doc::{Album, Element};
use skia_safe::{
    Canvas, ClipOp, Color, FilterMode, Font, Image, MipmapMode, Paint, RRect, Rect,
    SamplingOptions, jpeg_encoder, surfaces,
};

use crate::text::Fonts;
use crate::{Images, RenderError, draw_spread};

/// The longest side Claude reads as it is.
pub const MAX_SIDE: u32 = 1568;
/// The narrowest sheet; narrower requests are drawn this wide.
pub const MIN_WIDTH: u32 = 512;
const MAX_PIXELS: f32 = 1_150_000.0;
const GAP: f32 = 12.0;
/// The strip above a spread that holds its number.
const LABEL: f32 = 18.0;
/// Spreads stay at least this tall, so their photos and tags can be read.
const MIN_SPREAD_H: f32 = 220.0;
/// About this wide a photo in a grid of photos.
const PHOTO_CELL: f32 = 170.0;
const BACKDROP: Color = Color::from_rgb(0x2A, 0x2A, 0x2A);
const WELL: Color = Color::from_rgb(0x34, 0x34, 0x34);
const INK: Color = Color::from_rgb(0xF7, 0xF1, 0xEB);
const TAG: Color = Color::from_argb(0xD9, 0x15, 0x14, 0x17);

/// Where the items of a sheet go, in pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct SheetLayout {
    pub width: i32,
    pub height: i32,
    /// Pixels per millimetre of a spread's trim; 0 on a sheet of photos.
    pub px_per_mm: f32,
    /// One cell per item shown, in order: a spread's trim box, or a photo's square.
    pub cells: Vec<Rect>,
}

impl SheetLayout {
    /// How many of the items asked for fit on the sheet.
    pub fn shown(&self) -> usize {
        self.cells.len()
    }
}

fn sheet_width(width: u32) -> f32 {
    width.clamp(MIN_WIDTH, MAX_SIDE) as f32
}

fn max_height(width: f32) -> f32 {
    (MAX_PIXELS / width).min(MAX_SIDE as f32).floor()
}

/// Lays out up to `count` spreads of `album` on a sheet `width` px wide (512–1568): as many
/// columns (1–3) as keep each spread 220 px tall, and as many rows as fit.
pub fn spread_layout(album: &Album, count: usize, width: u32) -> SheetLayout {
    let width = sheet_width(width);
    let max_h = max_height(width);
    let trim = album.preset.spread();
    let aspect = (trim.w / trim.h) as f32;
    let fit_w = |cols: f32| ((width - GAP * (cols + 1.0)) / cols).floor();
    let cols = [3.0, 2.0, 1.0]
        .into_iter()
        .find(|&c| fit_w(c) / aspect >= MIN_SPREAD_H)
        .unwrap_or(1.0);
    let mut cell_w = fit_w(cols);
    // One spread taller than the sheet may be (a tall spread on a wide sheet): draw it smaller.
    let room = max_h - LABEL - 2.0 * GAP;
    if cell_w / aspect > room {
        cell_w = (room * aspect).floor();
    }
    let cell_h = (cell_w / aspect).round();
    let row = LABEL + cell_h + GAP;
    let rows = (((max_h - GAP) / row).floor() as usize).max(1);
    let cols = cols as usize;
    let cells = grid(count.min(cols * rows), cols, cell_w, cell_h, row, LABEL);
    SheetLayout {
        width: (GAP + cols as f32 * (cell_w + GAP)) as i32,
        height: height(&cells),
        px_per_mm: cell_w / trim.w as f32,
        cells,
    }
}

/// Lays out up to `count` photos in a grid of squares about 170 px wide.
pub fn photo_layout(count: usize, width: u32) -> SheetLayout {
    let width = sheet_width(width);
    let max_h = max_height(width);
    let cols = (width / PHOTO_CELL).round().max(1.0);
    let cell = ((width - GAP * (cols + 1.0)) / cols).floor();
    let row = cell + GAP;
    let rows = (((max_h - GAP) / row).floor() as usize).max(1);
    let cols = cols as usize;
    let cells = grid(count.min(cols * rows), cols, cell, cell, row, 0.0);
    SheetLayout {
        width: width as i32,
        height: height(&cells),
        px_per_mm: 0.0,
        cells,
    }
}

fn grid(n: usize, cols: usize, w: f32, h: f32, row: f32, label: f32) -> Vec<Rect> {
    (0..n)
        .map(|i| {
            let x = GAP + (i % cols) as f32 * (w + GAP);
            let y = GAP + (i / cols) as f32 * row + label;
            Rect::from_xywh(x, y, w, h)
        })
        .collect()
}

fn height(cells: &[Rect]) -> i32 {
    cells.iter().map(|c| c.bottom).fold(0.0, f32::max) as i32 + GAP as i32
}

/// Draws spreads `indices` (0-based) of `album` into `layout`'s cells: each spread's trim box
/// as `render_spread` draws it, its number above it, and with `tag` each photo frame's photo
/// id at its top-left corner.
pub fn spread_sheet(
    album: &Album,
    indices: &[usize],
    layout: &SheetLayout,
    images: &dyn Images,
    fonts: &Fonts,
    tag: Option<&dyn Fn(u32) -> String>,
) -> Result<Image, RenderError> {
    let mut surface = surface(layout)?;
    let canvas = surface.canvas();
    canvas.clear(BACKDROP);
    let ppm = layout.px_per_mm;
    // Whole pixels, so textures land on the same pixels as in `render_spread`.
    let bleed = (album.preset.bleed_mm as f32 * ppm).round();
    let number_font = fonts.label_font(13.0);
    let tag_font = fonts.label_font(11.0);
    for (&index, &cell) in indices.iter().zip(&layout.cells) {
        if let Some(font) = &number_font {
            let number = format!("s{}", index + 1);
            canvas.draw_str(number, (cell.left, cell.top - 6.0), font, &fill(INK));
        }
        canvas.save();
        canvas.clip_rect(cell, ClipOp::Intersect, true);
        canvas.draw_rect(cell, &fill(Color::WHITE));
        canvas.translate((cell.left - bleed, cell.top - bleed));
        let drawn = draw_spread(canvas, album, index, ppm, images, fonts);
        canvas.restore();
        drawn?;
        if let (Some(tag), Some(font)) = (tag, &tag_font) {
            for e in &album.spreads[index].elements {
                let Element::Photo(f) = e else { continue };
                let Some(photo) = f.photo.as_ref().filter(|_| !f.hidden) else {
                    continue;
                };
                let (x, y) = corner(f.rect.x, f.rect.y, f.rect.w, f.rect.h, f.rotation);
                let at = (cell.left + x as f32 * ppm, cell.top + y as f32 * ppm);
                label(canvas, &tag(photo.id), at, cell, font);
            }
        }
    }
    Ok(surface.image_snapshot())
}

/// Draws `photos` into `layout`'s squares, each whole (fitted, not cropped) with `tag` of its id.
pub fn photo_sheet(
    photos: &[u32],
    layout: &SheetLayout,
    images: &dyn Images,
    fonts: &Fonts,
    tag: &dyn Fn(u32) -> String,
) -> Result<Image, RenderError> {
    let mut surface = surface(layout)?;
    let canvas = surface.canvas();
    canvas.clear(BACKDROP);
    let font = fonts.label_font(11.0);
    let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    for (&id, &cell) in photos.iter().zip(&layout.cells) {
        canvas.draw_rect(cell, &fill(WELL));
        if let Some(image) = images.image(id) {
            let (iw, ih) = (image.width() as f32, image.height() as f32);
            let scale = (cell.width() / iw).min(cell.height() / ih);
            let (w, h) = (iw * scale, ih * scale);
            let dst = Rect::from_xywh(
                cell.left + (cell.width() - w) / 2.0,
                cell.top + (cell.height() - h) / 2.0,
                w,
                h,
            );
            canvas.draw_image_rect_with_sampling_options(&image, None, dst, sampling, &paint);
        }
        if let Some(font) = &font {
            label(
                canvas,
                &tag(id),
                (cell.left, cell.bottom - 18.0),
                cell,
                font,
            );
        }
    }
    Ok(surface.image_snapshot())
}

/// The image as JPEG bytes (`quality` 1–100, 4:2:0).
pub fn encode_jpeg(image: &Image, quality: u32) -> Option<Vec<u8>> {
    let options = jpeg_encoder::Options {
        quality,
        ..Default::default()
    };
    jpeg_encoder::encode_image(None, image, &options).map(|d| d.as_bytes().to_vec())
}

fn surface(layout: &SheetLayout) -> Result<skia_safe::Surface, RenderError> {
    let (w, h) = (layout.width, layout.height);
    surfaces::raster_n32_premul((w, h)).ok_or(RenderError::Surface(w, h))
}

/// The top-left of a rectangle's bounding box once turned `degrees` about its centre.
fn corner(x: f64, y: f64, w: f64, h: f64, degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let half_w = (w * cos.abs() + h * sin.abs()) / 2.0;
    let half_h = (w * sin.abs() + h * cos.abs()) / 2.0;
    (x + w / 2.0 - half_w, y + h / 2.0 - half_h)
}

/// A small dark tag with `text`, 3 px in from `at`, kept inside `cell`.
fn label(canvas: &Canvas, text: &str, at: (f32, f32), cell: Rect, font: &Font) {
    let (advance, _) = font.measure_str(text, None);
    let (w, h) = (advance + 8.0, 15.0);
    let x = (at.0 + 3.0).min(cell.right - w).max(cell.left);
    let y = (at.1 + 3.0).min(cell.bottom - h).max(cell.top);
    let back = Rect::from_xywh(x, y, w, h);
    canvas.draw_rrect(RRect::new_rect_xy(back, 3.0, 3.0), &fill(TAG));
    canvas.draw_str(text, (x + 4.0, y + 11.5), font, &fill(INK));
}

fn fill(color: Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_color(color);
    paint.set_anti_alias(true);
    paint
}

#[cfg(test)]
mod tests {
    use super::corner;

    #[test]
    fn a_turned_frame_tags_its_bounding_box() {
        assert_eq!(corner(10.0, 20.0, 40.0, 20.0, 0.0), (10.0, 20.0));
        let (x, y) = corner(10.0, 20.0, 40.0, 20.0, 90.0);
        assert!(
            (x - 20.0).abs() < 1e-9 && (y - 10.0).abs() < 1e-9,
            "{x} {y}"
        );
    }
}
