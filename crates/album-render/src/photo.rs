//! Drawing a photo into an area with its crop: shared by frames and photo backgrounds.

use album_doc::{Adjust, Crop};
use skia_safe::{
    Canvas, CubicResampler, FilterMode, Image, MipmapMode, Paint, Rect, SamplingOptions,
    canvas::SrcRectConstraint,
};

use crate::Placed;
use crate::adjust::{active, adjusted_paint};
use crate::placement::photo_placement;

/// Draws `image` placed in `area` by `crop`, through `adjust`, at `alpha`. The caller clips to
/// the area.
pub fn draw_photo(
    canvas: &Canvas,
    image: &Image,
    area: Rect,
    crop: Crop,
    adjust: Option<&Adjust>,
    alpha: f32,
) {
    let (iw, ih) = (f64::from(image.width()), f64::from(image.height()));
    let p = photo_placement(
        iw,
        ih,
        f64::from(area.width()),
        f64::from(area.height()),
        crop,
    );
    let dst = Rect::from_xywh(
        area.left + p.x as f32,
        area.top + p.y as f32,
        p.w as f32,
        p.h as f32,
    );
    let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::None);
    if let Some(a) = active(adjust)
        && let Some(paint) = adjusted_paint(image, dst, sampling, a, alpha)
    {
        canvas.draw_rect(dst, &paint);
        return;
    }
    let src = Rect::from_wh(iw as f32, ih as f32);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_alpha_f(alpha);
    canvas.draw_image_rect_with_sampling_options(
        image,
        Some((&src, SrcRectConstraint::Fast)),
        dst,
        sampling,
        &paint,
    );
}

/// Draws a ready layer with its top-left area corner at `origin` (mm), through `adjust`, at
/// `alpha`. The caller clips to the area.
pub fn draw_placed(
    canvas: &Canvas,
    placed: &Placed,
    origin: (f32, f32),
    adjust: Option<&Adjust>,
    alpha: f32,
) {
    let dst = placed.dst.with_offset(origin);
    let sampling = if placed.exact {
        SamplingOptions::new(FilterMode::Nearest, MipmapMode::None)
    } else {
        SamplingOptions::from(CubicResampler::mitchell())
    };
    if let Some(a) = active(adjust)
        && let Some(mut paint) = adjusted_paint(&placed.image, dst, sampling, a, alpha)
    {
        paint.set_anti_alias(!placed.exact);
        canvas.draw_rect(dst, &paint);
        return;
    }
    let mut paint = Paint::default();
    paint.set_anti_alias(!placed.exact);
    paint.set_alpha_f(alpha);
    canvas.draw_image_rect_with_sampling_options(&placed.image, None, dst, sampling, &paint);
}
