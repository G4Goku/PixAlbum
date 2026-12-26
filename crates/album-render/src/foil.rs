//! Metal foils: `assets/shaders/foil.sksl` as the fill (a line's stroke) of a shape, in the
//! shape's own millimetres. `packages/renderer/src/foil.ts` runs the same shader with the same
//! uniforms.

use std::cell::OnceCell;

use album_doc::{Foil, ornaments};
use skia_safe::{ColorSpace, Data, RuntimeEffect, Shader};

use crate::color::color4f;
use crate::shaders::NOISE;

const FOIL: &str = include_str!("../../../assets/shaders/foil.sksl");

/// The full SkSL: the shared noise helpers, then the foil.
pub fn foil_source() -> String {
    format!("{NOISE}\n{FOIL}")
}

thread_local! {
    static EFFECT: OnceCell<Option<RuntimeEffect>> = const { OnceCell::new() };
}

/// The uniforms, in the shader's order: dark, mid, light (4 floats each), size (w, h), seed.
pub fn foil_uniforms(foil: Foil, w: f32, h: f32, seed: u32) -> [f32; 15] {
    let [d, m, l] = ornaments().foil(foil).each_ref().map(|c| color4f(c, 1.0));
    [
        d.r,
        d.g,
        d.b,
        d.a,
        m.r,
        m.g,
        m.b,
        m.a,
        l.r,
        l.g,
        l.b,
        l.a,
        w,
        h,
        (seed % 997) as f32,
    ]
}

/// The foil's shader for a `w × h` shape, or none if it did not compile.
pub fn foil_shader(foil: Foil, w: f32, h: f32, seed: u32) -> Option<Shader> {
    EFFECT.with(|cell| {
        let effect = cell
            .get_or_init(|| RuntimeEffect::make_for_shader(foil_source(), None).ok())
            .as_ref()?;
        let bytes: Vec<u8> = foil_uniforms(foil, w, h, seed)
            .iter()
            .flat_map(|f| f.to_ne_bytes())
            .collect();
        effect
            .make_shader(Data::new_copy(&bytes), &[], None)
            .map(|s| s.with_working_color_space(ColorSpace::new_srgb(), None))
    })
}
