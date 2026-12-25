//! Photo frames, shapes and text boxes. Each element: an opacity layer, its drop shadow, then its
//! content, rotated about its centre.

use album_doc::{Element, PhotoFrame, Rect as MmRect, Shadow, Shape, ShapeKind};
use skia_safe::{BlurStyle, Canvas, ClipOp, MaskFilter, Paint, PaintStyle, RRect, Rect};

use crate::Images;
use crate::adjust::Grade;
use crate::color::color4f;
use crate::photo::{draw_photo, draw_placed};
use crate::text::{Fonts, UNITS_PER_MM};

/// The parts every element shares.
fn parts(e: &Element) -> (MmRect, f64, f64, Option<&Shadow>, bool) {
    match e {
        Element::Photo(f) => (f.rect, f.rotation, f.opacity, f.shadow.as_ref(), f.hidden),
        Element::Text(t) => (t.rect, t.rotation, t.opacity, t.shadow.as_ref(), t.hidden),
        Element::Shape(s) => (s.rect, s.rotation, s.opacity, s.shadow.as_ref(), s.hidden),
    }
}

pub fn draw(canvas: &Canvas, element: &Element, images: &dyn Images, fonts: &Fonts) {
    let (rect, rotation, opacity, shadow, hidden) = parts(element);
    if hidden {
        return;
    }
    let (w, h) = (rect.w as f32, rect.h as f32);
    let (cx, cy) = (
        (rect.x + rect.w / 2.0) as f32,
        (rect.y + rect.h / 2.0) as f32,
    );
    let layered = opacity < 1.0;
    if layered {
        canvas.save_layer_alpha_f(None, opacity as f32);
    }
    if let Some(s) = shadow {
        canvas.save();
        // The offset is on the page, so shadows of rotated elements all fall the same way.
        canvas.translate(((cx + s.dx_mm as f32), (cy + s.dy_mm as f32)));
        canvas.rotate(rotation as f32, None);
        canvas.translate((-w / 2.0, -h / 2.0));
        let mut paint = Paint::new(color4f(&s.color, s.opacity as f32), None);
        paint.set_anti_alias(true);
        if s.blur_mm > 0.0 {
            // Text paints in layout units, so its blur is scaled up to stay the same in mm.
            let units = if matches!(element, Element::Text(_)) {
                UNITS_PER_MM
            } else {
                1.0
            };
            paint.set_mask_filter(MaskFilter::blur(
                BlurStyle::Normal,
                (s.blur_mm / 2.0) as f32 * units,
                true,
            ));
        }
        silhouette(canvas, element, w, h, &paint, fonts);
        canvas.restore();
    }
    canvas.save();
    canvas.translate((cx, cy));
    canvas.rotate(rotation as f32, None);
    canvas.translate((-w / 2.0, -h / 2.0));
    match element {
        Element::Photo(f) => frame(canvas, f, w, h, images),
        Element::Shape(s) => shape(canvas, s, w, h),
        Element::Text(t) => fonts.draw(canvas, t, None),
    }
    canvas.restore();
    if layered {
        canvas.restore();
    }
}

/// A rounded rectangle of `w × h`, the radius limited to half the shorter side.
fn rounded(left: f32, top: f32, w: f32, h: f32, radius: f32) -> RRect {
    let r = radius.min(w / 2.0).min(h / 2.0).max(0.0);
    RRect::new_rect_xy(Rect::from_xywh(left, top, w, h), r, r)
}

/// The element's outline filled (and stroked, for strokes) with `paint`: what casts a shadow.
/// Text casts its glyphs.
fn silhouette(canvas: &Canvas, element: &Element, w: f32, h: f32, paint: &Paint, fonts: &Fonts) {
    match element {
        Element::Photo(f) => {
            canvas.draw_rrect(rounded(0.0, 0.0, w, h, f.radius_mm as f32), paint);
        }
        Element::Shape(s) => {
            let fill = s.fill.is_some().then_some(paint);
            let mut stroke = paint.clone();
            let stroke = s.stroke.as_ref().map(|st| {
                stroke.set_style(PaintStyle::Stroke);
                stroke.set_stroke_width(st.width_mm as f32);
                &stroke
            });
            outline(canvas, s, w, h, fill, stroke);
        }
        Element::Text(t) => fonts.draw(canvas, t, Some(paint)),
    }
}

pub(crate) fn frame(canvas: &Canvas, f: &PhotoFrame, w: f32, h: f32, images: &dyn Images) {
    let radius = f.radius_mm as f32;
    let adjust = f.adjust.as_ref();
    let lut = adjust
        .and_then(|a| a.active_look())
        .and_then(|id| images.look(id));
    let grade = Grade::of(adjust, lut.as_deref());
    if let Some(placed) = images.placed(f.id) {
        canvas.save();
        canvas.clip_rrect(rounded(0.0, 0.0, w, h, radius), ClipOp::Intersect, true);
        draw_placed(canvas, &placed, (0.0, 0.0), grade, 1.0);
        canvas.restore();
    } else if let Some(image) = f.photo.as_ref().and_then(|p| images.image(p.id)) {
        canvas.save();
        canvas.clip_rrect(rounded(0.0, 0.0, w, h, radius), ClipOp::Intersect, true);
        draw_photo(canvas, &image, Rect::from_wh(w, h), f.crop, grade, 1.0);
        canvas.restore();
    }
    if let Some(border) = f.border.as_ref().filter(|b| b.width_mm > 0.0) {
        // Inside the edge: the stroke's centre line is half its width in.
        let bw = border.width_mm as f32;
        let inset = bw / 2.0;
        let mut paint = Paint::new(color4f(&border.color, 1.0), None);
        paint.set_anti_alias(true);
        paint.set_style(PaintStyle::Stroke);
        paint.set_stroke_width(bw);
        canvas.draw_rrect(
            rounded(inset, inset, w - bw, h - bw, (radius - inset).max(0.0)),
            &paint,
        );
    }
}

fn shape(canvas: &Canvas, s: &Shape, w: f32, h: f32) {
    let fill = s.fill.as_ref().map(|c| {
        let mut p = Paint::new(color4f(c, 1.0), None);
        p.set_anti_alias(true);
        p
    });
    let stroke = s.stroke.as_ref().map(|st| {
        let mut p = Paint::new(color4f(&st.color, 1.0), None);
        p.set_anti_alias(true);
        p.set_style(PaintStyle::Stroke);
        p.set_stroke_width(st.width_mm as f32);
        p
    });
    outline(canvas, s, w, h, fill.as_ref(), stroke.as_ref());
}

/// Draws the shape's geometry: fill first, then the stroke centred on the outline. Lines run
/// from the left-middle to the right-middle and are stroke only.
fn outline(
    canvas: &Canvas,
    s: &Shape,
    w: f32,
    h: f32,
    fill: Option<&Paint>,
    stroke: Option<&Paint>,
) {
    for paint in [fill, stroke].into_iter().flatten() {
        match s.shape {
            ShapeKind::Rectangle => {
                canvas.draw_rrect(rounded(0.0, 0.0, w, h, s.radius_mm as f32), paint);
            }
            ShapeKind::Ellipse => {
                canvas.draw_oval(Rect::from_wh(w, h), paint);
            }
            ShapeKind::Line => {
                if paint.style() == PaintStyle::Stroke {
                    canvas.draw_line((0.0, h / 2.0), (w, h / 2.0), paint);
                }
            }
        }
    }
}
