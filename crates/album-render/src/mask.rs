//! Photo frame masks and element blend modes. A frame's outline follows its mask shape (the
//! rounded rectangle for none); a fade is an alpha ramp drawn over the frame's layer with
//! `DstIn`. `packages/renderer/src/mask.ts` does the same with the same numbers.

use album_doc::{Blend, Element, Fade, FadeEdge, FrameMask, MaskShape, Shape, ShapeKind};
use skia_safe::gradient::{
    Colors, Gradient, Interpolation, interpolation, shaders::linear_gradient,
};
use skia_safe::{
    BlendMode, Canvas, ClipOp, Color4f, Paint, Path, PathBuilder, Point, RRect, Rect, TileMode,
    Vector,
};

/// A smoothstep ramp sampled at t = 0, ¼, ½, ¾, 1: the alphas of a fade from its edge inward.
pub const RAMP: [f32; 5] = [0.0, 0.156_25, 0.5, 0.843_75, 1.0];

/// How far a bulging side comes in at its corners, as a share of the width.
pub const BULGE: f32 = 0.3;
/// The heights of a wave's two control points, as shares of the frame's.
pub const WAVE: [f32; 2] = [0.6, 0.35];

/// The radius of each corner: top left, top right, bottom right, bottom left.
pub type Radii = [f32; 4];

/// An element's corner radii: its own for each corner, or the one for all.
pub fn radii(radius_mm: f64, corners_mm: Option<[f64; 4]>) -> Radii {
    corners_mm.map_or([radius_mm as f32; 4], |c| c.map(|r| r as f32))
}

/// `radii` made to fit `w × h`: one radius for all is limited to half the shorter side;
/// different ones shrink together until no side is shorter than its two corners.
pub fn fit_radii(radii: Radii, w: f32, h: f32) -> Radii {
    let [tl, tr, br, bl] = radii.map(|r| r.max(0.0));
    if tl == tr && tr == br && br == bl {
        return [tl.min(w / 2.0).min(h / 2.0).max(0.0); 4];
    }
    let side = |length: f32, a: f32, b: f32| {
        if a + b > length {
            length / (a + b)
        } else {
            1.0
        }
    };
    let k = side(w, tl, tr)
        .min(side(w, bl, br))
        .min(side(h, tl, bl))
        .min(side(h, tr, br))
        .max(0.0);
    [tl * k, tr * k, br * k, bl * k]
}

/// A rounded rectangle of `w × h`.
pub fn rounded(left: f32, top: f32, w: f32, h: f32, radii: Radii) -> RRect {
    let rect = Rect::from_xywh(left, top, w, h);
    let r = fit_radii(radii, w, h);
    if r[1..].iter().all(|v| *v == r[0]) {
        return RRect::new_rect_xy(rect, r[0], r[0]);
    }
    RRect::new_rect_radii(rect, &r.map(|r| Vector::new(r, r)))
}

fn shape_of(mask: Option<&FrameMask>) -> MaskShape {
    mask.map_or(MaskShape::Rect, |m| m.shape)
}

/// The outline of a frame cut to `shape` in the box at (`left`, `top`), `w × h`. Only
/// rectangles take the corner radii.
pub fn outline_path(shape: MaskShape, left: f32, top: f32, w: f32, h: f32, radii: Radii) -> Path {
    match shape {
        MaskShape::Rect => Path::rrect(rounded(left, top, w, h, radii), None),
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
        MaskShape::RoundLeft | MaskShape::RoundRight | MaskShape::Lens => {
            // Each bulging side is a parabola that touches the box halfway down.
            let deep = BULGE * w;
            let l = if shape == MaskShape::RoundRight {
                0.0
            } else {
                deep
            };
            let r = if shape == MaskShape::RoundLeft {
                0.0
            } else {
                deep
            };
            let (right, bottom, middle) = (left + w, top + h, top + h / 2.0);
            let mut b = PathBuilder::new();
            b.move_to((left + l, top))
                .line_to((right - r, top))
                .quad_to((right + r, middle), (right - r, bottom))
                .line_to((left + l, bottom))
                .quad_to((left - l, middle), (left + l, top))
                .close();
            b.detach()
        }
        MaskShape::Wave => {
            let mut b = PathBuilder::new();
            b.move_to((left, top))
                .cubic_to(
                    (left + w / 3.0, top + WAVE[0] * h),
                    (left + 2.0 * w / 3.0, top + WAVE[1] * h),
                    (left + w, top + h),
                )
                .line_to((left, top + h))
                .close();
            b.detach()
        }
    }
}

/// Clips to the frame's outline. Rectangles keep the rounded-rect clip they always had.
pub fn clip_outline(canvas: &Canvas, mask: Option<&FrameMask>, w: f32, h: f32, radii: Radii) {
    match shape_of(mask) {
        MaskShape::Rect => {
            canvas.clip_rrect(rounded(0.0, 0.0, w, h, radii), ClipOp::Intersect, true);
        }
        shape => {
            canvas.clip_path(
                &outline_path(shape, 0.0, 0.0, w, h, radii),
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
    radii: Radii,
    paint: &Paint,
) {
    match shape_of(mask) {
        MaskShape::Rect => {
            canvas.draw_rrect(rounded(left, top, w, h, radii), paint);
        }
        shape => {
            canvas.draw_path(&outline_path(shape, left, top, w, h, radii), paint);
        }
    }
}

/// Whether the element is a frame with a fade or a brush edge (no border, no shadow), or a
/// shape that fades (no shadow).
pub fn soft_edged(element: &Element) -> bool {
    match element {
        Element::Photo(f) => f.mask.is_some_and(|m| m.is_soft()),
        Element::Shape(s) => shape_fade(s).is_some(),
        Element::Text(_) => false,
    }
}

/// The fade a shape draws with: lines have none.
pub fn shape_fade(s: &Shape) -> Option<&Fade> {
    s.fade
        .as_ref()
        .filter(|_| s.shape != ShapeKind::Line && s.rect.w > 0.0 && s.rect.h > 0.0)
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
        FadeEdge::Sides => ramp(p(0.0, 0.0), p(w, 0.0), size / 2.0, true),
        FadeEdge::Ends => ramp(p(0.0, 0.0), p(0.0, h), size / 2.0, true),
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
