//! One photo frame drawn on its own, as it prints, for measuring its colour (the export's
//! colour-consistency check): crop, adjustments and look as on the spread, but upright, fully
//! opaque, with no border or shadow, on a transparent surface the size of the frame.

use album_doc::PhotoFrame;
use skia_safe::{Color, Image, surfaces};

use crate::Images;
use crate::elements::frame;

/// Frame `f` alone at `px_per_mm` (at least 1 × 1 px), or None when it has no photo, the photo
/// is not available, or no surface could be made.
pub fn render_frame_alone(f: &PhotoFrame, px_per_mm: f32, images: &dyn Images) -> Option<Image> {
    let photo = f.photo.as_ref()?;
    if images.placed(f.id).is_none() && images.image(photo.id).is_none() {
        return None;
    }
    let (w, h) = (f.rect.w as f32, f.rect.h as f32);
    let px = |mm: f32| ((mm * px_per_mm).round() as i32).max(1);
    let (pw, ph) = (px(w), px(h));
    let mut surface = surfaces::raster_n32_premul((pw, ph))?;
    let canvas = surface.canvas();
    canvas.clear(Color::TRANSPARENT);
    canvas.scale((pw as f32 / w, ph as f32 / h));
    let mut bare = f.clone();
    bare.border = None;
    frame(canvas, &bare, w, h, images);
    Some(surface.image_snapshot())
}
