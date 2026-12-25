//! The procedural textures: SkSL from `assets/shaders/`, the same files the editor loads.

use album_doc::Texture;
use skia_safe::{ColorSpace, Data, RuntimeEffect, Shader};

use crate::color::color4f;

pub(crate) const NOISE: &str = include_str!("../../../assets/shaders/noise.sksl");
const PAPER: &str = include_str!("../../../assets/shaders/paper.sksl");
const LINEN: &str = include_str!("../../../assets/shaders/linen.sksl");
const CANVAS: &str = include_str!("../../../assets/shaders/canvas.sksl");
const SPECKLE: &str = include_str!("../../../assets/shaders/speckle.sksl");

/// The full SkSL for a texture: the shared helpers, then the texture itself.
pub fn source(texture: Texture) -> String {
    let body = match texture {
        Texture::Paper => PAPER,
        Texture::Linen => LINEN,
        Texture::Canvas => CANVAS,
        Texture::Speckle => SPECKLE,
    };
    format!("{NOISE}\n{body}")
}

/// A shader drawing the texture in millimetre coordinates. Uniforms, in order: `color`
/// (4 floats), `ink` (4 floats), `scale`. The shader works in sRGB, as in the editor; Skia
/// converts its result to the output's colour space.
pub fn texture(texture: Texture, color: &str, ink: &str, scale: f64) -> Result<Shader, String> {
    let effect = RuntimeEffect::make_for_shader(source(texture), None)?;
    let (c, i) = (color4f(color, 1.0), color4f(ink, 1.0));
    let floats = [c.r, c.g, c.b, c.a, i.r, i.g, i.b, i.a, scale as f32];
    let bytes: Vec<u8> = floats.iter().flat_map(|f| f.to_ne_bytes()).collect();
    effect
        .make_shader(Data::new_copy(&bytes), &[], None)
        .map(|s| s.with_working_color_space(ColorSpace::new_srgb(), None))
        .ok_or_else(|| "the texture's uniforms do not match its shader".to_string())
}
