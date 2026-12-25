//! Photo adjustments: `assets/shaders/adjust.sksl` over the photo, the shader the editor runs.

use album_doc::{Adjust, Lut};
use skia_safe::{
    AlphaType, Color, ColorSpace, ColorType, Data, FilterMode, Image, ImageInfo, Matrix,
    MipmapMode, Paint, Rect, RuntimeEffect, SamplingOptions, Shader, TileMode, image, images,
    shaders,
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

/// A frame's adjustments, with its look's LUT when the look is known.
#[derive(Clone, Copy)]
pub struct Grade<'a> {
    pub adjust: &'a Adjust,
    pub lut: Option<&'a Lut>,
}

impl<'a> Grade<'a> {
    /// None when there is nothing to draw differently.
    pub fn of(adjust: Option<&'a Adjust>, lut: Option<&'a Lut>) -> Option<Self> {
        active(adjust).map(|adjust| Self { adjust, lut })
    }
}

/// Tiles a row for a LUT of `size`: about square.
fn columns(size: usize) -> usize {
    (1..=size).find(|c| c * c >= size).unwrap_or(size)
}

/// The LUT as the shader reads it: blue slices as tiles, `columns` to a row, red across and
/// green down inside a tile. Half-float RGBA (GPUs sample it; 32-bit floats they may not),
/// tagged sRGB like the shader's working space. Skia rounds to half floats, as in the editor.
pub fn lut_image(lut: &Lut) -> Option<Image> {
    let n = lut.size;
    let cols = columns(n);
    let rows = n.div_ceil(cols);
    let (w, h) = (cols * n, rows * n);
    let mut px = vec![0f32; w * h * 4];
    for b in 0..n {
        let (tx, ty) = ((b % cols) * n, (b / cols) * n);
        for g in 0..n {
            for r in 0..n {
                let at = ((ty + g) * w + tx + r) * 4;
                let from = (r + n * (g + n * b)) * 3;
                px[at..at + 3].copy_from_slice(&lut.rgb[from..from + 3]);
                px[at + 3] = 1.0;
            }
        }
    }
    let info = ImageInfo::new(
        (w as i32, h as i32),
        ColorType::RGBAF32,
        AlphaType::Premul,
        ColorSpace::new_srgb(),
    );
    let bytes: Vec<u8> = px.iter().flat_map(|f| f.to_ne_bytes()).collect();
    let floats = images::raster_from_data(&info, Data::new_copy(&bytes), w * 16)?;
    let half = info.with_color_type(ColorType::RGBAF16);
    let mut out = vec![0u8; w * h * 8];
    floats
        .read_pixels(&half, &mut out, w * 8, (0, 0), image::CachingHint::Disallow)
        .then_some(())?;
    images::raster_from_data(&half, Data::new_copy(&out), w * 8)
}

/// The shader's look child and its uniforms: amount, size and columns. Without a LUT, an
/// unused colour and amount 0.
fn look_child(lut: Option<&Lut>, amount: f32) -> Option<(Shader, [f32; 3])> {
    let Some(lut) = lut.filter(|_| amount > 0.0) else {
        return Some((shaders::color(Color::BLACK), [0.0, 2.0, 1.0]));
    };
    let nearest = SamplingOptions::new(FilterMode::Nearest, MipmapMode::None);
    let shader = lut_image(lut)?.to_shader((TileMode::Clamp, TileMode::Clamp), nearest, None)?;
    Some((shader, [amount, lut.size as f32, columns(lut.size) as f32]))
}

/// A paint that draws `image` stretched over `dst`, sampled with `sampling`, through the
/// adjustments and look, at `alpha`. Draw `dst` with it.
pub fn adjusted_paint(
    image: &Image,
    dst: Rect,
    sampling: SamplingOptions,
    grade: Grade,
    alpha: f32,
) -> Option<Paint> {
    let (iw, ih) = (image.width() as f32, image.height() as f32);
    let mut place = Matrix::translate((dst.left, dst.top));
    place.pre_scale((dst.width() / iw, dst.height() / ih), None);
    let photo = image.to_shader((TileMode::Clamp, TileMode::Clamp), sampling, &place)?;
    let [exposure, contrast, warmth, saturation, amount] = grade.adjust.uniforms();
    let (lut, [amount, size, cols]) = look_child(grade.lut, amount)?;
    let bytes: Vec<u8> = [exposure, contrast, warmth, saturation, amount, size, cols]
        .iter()
        .flat_map(|f| f.to_ne_bytes())
        .collect();
    // In sRGB, as in the editor, also on surfaces without a colour space (contact sheets).
    let shader = EFFECT
        .with(|e| e.make_shader(Data::new_copy(&bytes), &[photo.into(), lut.into()], None))?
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
