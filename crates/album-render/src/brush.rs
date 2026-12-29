//! Dry-brush edges on photo frames: `assets/shaders/brush.sksl` drawn with `DstIn` over the
//! frame's layer. `packages/renderer/src/brush.ts` runs the same shader with the same uniforms.

use std::cell::OnceCell;

use album_doc::{Brush, MaskShape};
use skia_safe::{BlendMode, Canvas, ClipOp, Data, Paint, Rect, RuntimeEffect};

use crate::mask::{BULGE, Radii, fit_radii};
use crate::shaders::NOISE;

const BRUSH: &str = include_str!("../../../assets/shaders/brush.sksl");

/// How far past the frame the brush pass reaches: it keeps the frame's anti-aliased edge
/// pixels inside the (hard) clip that bounds the shader's cost.
const OUTSET_MM: f32 = 1.0;

/// The frame's box with the outset: the bounds of a soft-edged frame's layer and brush pass.
pub fn soft_bounds(w: f32, h: f32) -> Rect {
    let o = OUTSET_MM;
    Rect::from_xywh(-o, -o, w + 2.0 * o, h + 2.0 * o)
}

/// The full SkSL: the shared noise helpers, then the brush.
pub fn brush_source() -> String {
    format!("{NOISE}\n{BRUSH}")
}

thread_local! {
    static EFFECT: OnceCell<Option<RuntimeEffect>> = const { OnceCell::new() };
}

/// The brush's band in mm: `size` times half the frame's shorter side.
pub fn brush_width(brush: &Brush, w: f32, h: f32) -> f32 {
    (brush.size as f32 * w.min(h) / 2.0).max(0.01)
}

/// The uniforms, in the shader's order: size (w, h), shape, width, seed, the corner radii.
pub fn brush_uniforms(
    brush: &Brush,
    shape: MaskShape,
    w: f32,
    h: f32,
    radii: Radii,
    seed: u32,
) -> [f32; 9] {
    let shape = match shape {
        MaskShape::Rect => 0.0,
        MaskShape::Oval => 1.0,
        MaskShape::Circle => 2.0,
        MaskShape::Arch => 3.0,
        MaskShape::RoundLeft => 4.0,
        MaskShape::RoundRight => 5.0,
        MaskShape::Lens => 6.0,
        MaskShape::Wave => 7.0,
    };
    let [tl, tr, br, bl] = fit_radii(radii, w, h);
    let width = brush_width(brush, w, h);
    [w, h, shape, width, seed as f32, tl, tr, br, bl]
}

/// A rectangle wholly at least the band's width inside the outline, where the shader returns 1:
/// the brush pass skips it, so only the band pays for the noise.
pub fn brush_interior(shape: MaskShape, w: f32, h: f32, radii: Radii, width: f32) -> Option<Rect> {
    let (hw, hh) = (w / 2.0, h / 2.0);
    let centred = |x: f32, y: f32| Rect::from_xywh(hw - x, hh - y, 2.0 * x, 2.0 * y);
    let inner = match shape {
        MaskShape::Rect => {
            let largest = fit_radii(radii, w, h).into_iter().fold(0.0, f32::max);
            let inset = width + largest;
            centred(hw - inset, hh - inset)
        }
        MaskShape::Oval => {
            // d ≥ width where |c / half| ≤ k; the rect inscribed in that ellipse.
            let k = 1.0 - width / hw.min(hh);
            centred(k * hw / 2f32.sqrt(), k * hh / 2f32.sqrt())
        }
        MaskShape::Circle => {
            let r = (hw.min(hh) - width) / 2f32.sqrt();
            centred(r, r)
        }
        MaskShape::Arch => {
            let r = hw.min(h);
            Rect::from_ltrb(width, r + width, w - width, h - width)
        }
        // The shader's distance to a curve is a little generous: twice the band clears it.
        MaskShape::RoundLeft | MaskShape::RoundRight | MaskShape::Lens => {
            let side = |bulges: bool| {
                if bulges {
                    BULGE * w + 2.0 * width
                } else {
                    width
                }
            };
            Rect::from_ltrb(
                side(shape != MaskShape::RoundRight),
                width,
                w - side(shape != MaskShape::RoundLeft),
                h - width,
            )
        }
        // The wave leaves no useful rectangle.
        MaskShape::Wave => return None,
    };
    (inner.width() > 0.0 && inner.height() > 0.0).then_some(inner)
}

/// Eats the brush edge into what is in the current layer (`w × h` at the origin).
pub fn draw_brush(
    canvas: &Canvas,
    brush: &Brush,
    shape: MaskShape,
    w: f32,
    h: f32,
    radii: Radii,
    seed: u32,
) {
    brush_pass(canvas, brush, shape, (w, h, radii), seed, true);
}

/// The brush pass; `skip` leaves out the interior (off only in tests, to check it is opaque).
fn brush_pass(
    canvas: &Canvas,
    brush: &Brush,
    shape: MaskShape,
    (w, h, radii): (f32, f32, Radii),
    seed: u32,
    skip: bool,
) {
    let floats = brush_uniforms(brush, shape, w, h, radii, seed);
    let bytes: Vec<u8> = floats.iter().flat_map(|f| f.to_ne_bytes()).collect();
    let shader = EFFECT.with(|cell| {
        cell.get_or_init(|| RuntimeEffect::make_for_shader(brush_source(), None).ok())
            .as_ref()
            .and_then(|e| e.make_shader(Data::new_copy(&bytes), &[], None))
    });
    let Some(shader) = shader else {
        return;
    };
    let mut paint = Paint::default();
    paint.set_blend_mode(BlendMode::DstIn);
    paint.set_shader(shader);
    canvas.save();
    canvas.clip_rect(soft_bounds(w, h), ClipOp::Intersect, false);
    if let Some(inner) = brush_interior(shape, w, h, radii, floats[3]).filter(|_| skip) {
        canvas.clip_rect(inner, ClipOp::Difference, false);
    }
    canvas.draw_paint(&paint);
    canvas.restore();
}

#[cfg(test)]
#[path = "brush_tests.rs"]
mod tests;
