//! Photo frame masks and element blend modes. A frame's outline follows its mask shape (the
//! rounded rectangle for none); a fade is an alpha ramp drawn over the frame's layer with
//! `DstIn`. `packages/renderer/src/mask.ts` does the same with the same numbers.

use album_doc::{Blend, Element, Fade, FadeEdge, FrameMask, MaskShape};
use skia_safe::gradient::{
    Colors, Gradient, Interpolation, interpolation, shaders::linear_gradient,
};
use skia_safe::{
    BlendMode, Canvas, ClipOp, Color4f, Paint, Path, PathBuilder, Point, RRect, Rect, TileMode,
};

/// A smoothstep ramp sampled at t = 0, ¼, ½, ¾, 1: the alphas of a fade from its edge inward.
pub const RAMP: [f32; 5] = [0.0, 0.156_25, 0.5, 0.843_75, 1.0];

/// A rounded rectangle of `w × h`, the radius limited to half the shorter side.
pub fn rounded(left: f32, top: f32, w: f32, h: f32, radius: f32) -> RRect {
    let r = radius.min(w / 2.0).min(h / 2.0).max(0.0);
    RRect::new_rect_xy(Rect::from_xywh(left, top, w, h), r, r)
}

fn shape_of(mask: Option<&FrameMask>) -> MaskShape {
    mask.map_or(MaskShape::Rect, |m| m.shape)
}

/// The outline of a frame cut to `shape` in the box at (`left`, `top`), `w × h`. Only
/// rectangles take the corner radius.
pub fn outline_path(shape: MaskShape, left: f32, top: f32, w: f32, h: f32, radius: f32) -> Path {
    match shape {
        MaskShape::Rect => Path::rrect(rounded(left, top, w, h, radius), None),
        MaskShape::Oval => Path::oval(Rect::from_xywh(left, top, w, h), None),
        MaskShape::Circle => {
            let d = w.min(h);
            let (x, y) = (left + (w - d) / 2.0, top + (h - d) / 2.0);
            Path::oval(Rect::from_xywh(x, y, d, d), None)
        }
        MaskShape::Arch => {
            // The top is half of an ellipse as wide as the box and `r` tall.
            let r = (w / 2.0).min(h).max(0.0);
            let mut b = PathBuilder::new();
            b.move_to((left, top + h))
                .line_to((left, top + r))
                .arc_to(Rect::from_xywh(left, top, w, 2.0 * r), 180.0, 180.0, false)
                .line_to((left + w, top + h))
                .close();
            b.detach()
        }
    }
}

/// Clips to the frame's outline. Rectangles keep the rounded-rect clip they always had.
pub fn clip_outline(canvas: &Canvas, mask: Option<&FrameMask>, w: f32, h: f32, radius: f32) {
    match shape_of(mask) {
        MaskShape::Rect => {
            canvas.clip_rrect(rounded(0.0, 0.0, w, h, radius), ClipOp::Intersect, true);
        }
        shape => {
            canvas.clip_path(
                &outline_path(shape, 0.0, 0.0, w, h, radius),
                ClipOp::Intersect,
                true,
            );
        }
    }
}

/// Draws the outline of the box at (`left`, `top`) with `paint` (a fill, a stroke, a shadow).
pub fn draw_outline(
    canvas: &Canvas,
    mask: Option<&FrameMask>,
    (left, top, w, h): (f32, f32, f32, f32),
    radius: f32,
    paint: &Paint,
) {
    match shape_of(mask) {
        MaskShape::Rect => {
            canvas.draw_rrect(rounded(left, top, w, h, radius), paint);
        }
        shape => {
            canvas.draw_path(&outline_path(shape, left, top, w, h, radius), paint);
        }
    }
}

/// The frame's fade, if any.
pub fn fade_of(mask: Option<&FrameMask>) -> Option<Fade> {
    mask.and_then(|m| m.fade)
}

/// Whether the element is a frame that fades (and so casts no shadow).
pub fn fades(element: &Element) -> bool {
    matches!(element, Element::Photo(f) if fade_of(f.mask.as_ref()).is_some())
}

/// The stops of a ramp `a` long (0–1 of the gradient) at the start, and, when `both`, the same
/// ramp mirrored at the end.
pub fn ramp_stops(a: f32, both: bool) -> (Vec<f32>, Vec<f32>) {
    let a = a.clamp(0.0, if both { 0.5 } else { 1.0 });
    let mut pos: Vec<f32> = (0..5).map(|i| a * i as f32 / 4.0).collect();
    let mut alpha = RAMP.to_vec();
    if both {
        pos.extend((0..5).rev().map(|i| 1.0 - a * i as f32 / 4.0));
        alpha.extend(RAMP.iter().rev());
    }
    (pos, alpha)
}

/// Fades what is in the current layer (`w × h` at the origin) toward the fade's edge.
pub fn draw_fade(canvas: &Canvas, fade: &Fade, w: f32, h: f32) {
    let size = fade.size as f32;
    let ramp = |from: Point, to: Point, a: f32, both: bool| {
        let (pos, alpha) = ramp_stops(a, both);
        let colors: Vec<Color4f> = alpha
            .iter()
            .map(|&a| Color4f::new(0.0, 0.0, 0.0, a))
            .collect();
        let gradient = Gradient::new(
            Colors::new(&colors, Some(&pos), TileMode::Clamp, None),
            Interpolation {
                color_space: interpolation::ColorSpace::SRGB,
                ..Interpolation::default()
            },
        );
        let mut paint = Paint::default();
        paint.set_blend_mode(BlendMode::DstIn);
        if let Some(shader) = linear_gradient((from, to), &gradient, None) {
            paint.set_shader(shader);
            // The whole layer, not the frame's rect: a rect's anti-aliased edge would keep half
            // of the frame's edge pixels, a faint line round a fade. The ramp clamps beyond it.
            canvas.draw_paint(&paint);
        }
    };
    let p = Point::new;
    match fade.edge {
        FadeEdge::Left => ramp(p(0.0, 0.0), p(w, 0.0), size, false),
        FadeEdge::Right => ramp(p(w, 0.0), p(0.0, 0.0), size, false),
        FadeEdge::Top => ramp(p(0.0, 0.0), p(0.0, h), size, false),
        FadeEdge::Bottom => ramp(p(0.0, h), p(0.0, 0.0), size, false),
        FadeEdge::Edges => {
            let length = size * w.min(h) / 2.0;
            ramp(p(0.0, 0.0), p(w, 0.0), length / w, true);
            ramp(p(0.0, 0.0), p(0.0, h), length / h, true);
        }
    }
}

/// Skia's mode for a blend.
pub fn blend_mode(blend: Blend) -> BlendMode {
    match blend {
        Blend::Normal => BlendMode::SrcOver,
        Blend::Multiply => BlendMode::Multiply,
        Blend::Screen => BlendMode::Screen,
        Blend::Overlay => BlendMode::Overlay,
        Blend::SoftLight => BlendMode::SoftLight,
        Blend::Darken => BlendMode::Darken,
        Blend::Lighten => BlendMode::Lighten,
    }
}

#[cfg(test)]
mod tests {
    use skia_safe::canvas::SaveLayerRec;
    use skia_safe::{AlphaType, Color, ColorType, ImageInfo, surfaces};

    use super::*;

    /// A frame whose edges fall mid-pixel, faded on all edges, leaves no line at its edge.
    #[test]
    fn a_fade_leaves_no_line_at_an_edge_between_pixels() {
        let mut surface = surfaces::raster_n32_premul((40, 40)).unwrap();
        let canvas = surface.canvas();
        canvas.clear(Color::TRANSPARENT);
        canvas.translate((10.5, 10.5));
        canvas.save_layer(&SaveLayerRec::default());
        let mut red = Paint::new(Color4f::new(1.0, 0.0, 0.0, 1.0), None);
        red.set_anti_alias(true);
        canvas.draw_rect(Rect::from_wh(20.0, 20.0), &red);
        let fade = Fade {
            edge: FadeEdge::Edges,
            size: 0.5,
        };
        draw_fade(canvas, &fade, 20.0, 20.0);
        canvas.restore();
        let info = ImageInfo::new((40, 40), ColorType::RGBA8888, AlphaType::Unpremul, None);
        let mut px = vec![0u8; 40 * 40 * 4];
        assert!(surface.read_pixels(&info, &mut px, 40 * 4, (0, 0)));
        let alpha = |x: usize, y: usize| px[(y * 40 + x) * 4 + 3];
        // Pixel 10 is half inside the frame, on the middle of its left edge.
        assert!(alpha(10, 20) < 8, "edge alpha {}", alpha(10, 20));
        assert!(alpha(20, 20) > 240, "centre alpha {}", alpha(20, 20));
    }
}
