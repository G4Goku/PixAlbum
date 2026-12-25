//! Photo adjustments: `assets/shaders/adjust.sksl` over the photo, the shader the editor runs.

use album_doc::Adjust;
use skia_safe::{
    ColorSpace, Data, Image, Matrix, Paint, Rect, RuntimeEffect, SamplingOptions, TileMode,
};

const SOURCE: &str = include_str!("../../../assets/shaders/adjust.sksl");

thread_local! {
    static EFFECT: RuntimeEffect = RuntimeEffect::make_for_shader(SOURCE, None)
        .unwrap_or_else(|e| panic!("adjust.sksl does not compile: {e}"));
}

/// The adjustments worth drawing: none when absent or neutral, so plain photos draw as before.
pub fn active(adjust: Option<&Adjust>) -> Option<&Adjust> {
    adjust.filter(|a| !a.is_neutral())
}

/// A paint that draws `image` stretched over `dst`, sampled with `sampling`, through the
/// adjustments, at `alpha`. Draw `dst` with it.
pub fn adjusted_paint(
    image: &Image,
    dst: Rect,
    sampling: SamplingOptions,
    adjust: &Adjust,
    alpha: f32,
) -> Option<Paint> {
    let (iw, ih) = (image.width() as f32, image.height() as f32);
    let mut place = Matrix::translate((dst.left, dst.top));
    place.pre_scale((dst.width() / iw, dst.height() / ih), None);
    let photo = image.to_shader((TileMode::Clamp, TileMode::Clamp), sampling, &place)?;
    let bytes: Vec<u8> = adjust
        .uniforms()
        .iter()
        .flat_map(|f| f.to_ne_bytes())
        .collect();
    // In sRGB, as in the editor, also on surfaces without a colour space (contact sheets).
    let shader = EFFECT
        .with(|e| e.make_shader(Data::new_copy(&bytes), &[photo.into()], None))?
        .with_working_color_space(ColorSpace::new_srgb(), None);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_alpha_f(alpha);
    paint.set_shader(shader);
    Some(paint)
}

#[cfg(test)]
#[path = "adjust_tests.rs"]
mod tests;
