//! Photo frames, shapes and text boxes. Each element: an opacity layer, its drop shadow, then its
//! content, rotated about its centre.

use album_doc::{Element, PhotoFrame, Rect as MmRect, Shadow, Shape, ShapeKind, ornaments};
use skia_safe::canvas::{SaveLayerFlags, SaveLayerRec};
use skia_safe::{BlurStyle, Canvas, ColorSpace, MaskFilter, Paint, PaintStyle, Rect};

use crate::Images;
use crate::adjust::Grade;
use crate::brush::{draw_brush, soft_bounds};
use crate::color::color4f;
use crate::foil::foil_shader;
use crate::mask::{
    blend_mode, clip_outline, draw_fade, draw_outline, radii, rounded, shape_fade, soft_edged,
};
use crate::ornament::ornament_path;
use crate::photo::{draw_photo, draw_placed};
use crate::text::{Fonts, UNITS_PER_MM};

/// Whether the canvas composites in a space other than sRGB (export's working space).
fn wide_canvas(canvas: &Canvas) -> bool {
    canvas
        .image_info()
        .color_space()
        .is_some_and(|cs| !cs.is_srgb())
}

/// The parts every element shares.
fn parts(e: &Element) -> (MmRect, f64, f64, Option<&Shadow>, bool) {
    match e {
        Element::Photo(f) => (f.rect, f.rotation, f.opacity, f.shadow.as_ref(), f.hidden),
        Element::Text(t) => (
            t.rect,
            t.rotation,
            t.opacity,
            t.shadow.as_ref(),
            // A design's sample words are for the editor: nothing made here shows them.
            t.hidden || t.sample,
        ),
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
    let blend = element.blend();
    let layered = opacity < 1.0 || !blend.is_normal();
    if layered && blend.is_normal() {
        canvas.save_layer_alpha_f(None, opacity as f32);
    }
    let srgb_backdrop = !blend.is_normal() && wide_canvas(canvas);
    if srgb_backdrop {
        // Blend in sRGB, as the editor does, whatever space the canvas is in (export composites
        // in Adobe RGB for a lab): an sRGB copy of what is beneath, blended into, converted back.
        let srgb = ColorSpace::new_srgb();
        canvas.save_layer(
            &SaveLayerRec::default()
                .color_space(&srgb)
                .flags(SaveLayerFlags::INIT_WITH_PREVIOUS),
        );
    }
    if layered && !blend.is_normal() {
        let mut paint = Paint::default();
        paint.set_alpha_f(opacity as f32);
        paint.set_blend_mode(blend_mode(blend));
        canvas.save_layer(&SaveLayerRec::default().paint(&paint));
    }
    // A soft edge (a fade or a brush edge) casts no shadow: a hard shadow under a soft edge looks wrong.
    if let Some(s) = shadow.filter(|_| !soft_edged(element)) {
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
    if srgb_backdrop {
        canvas.restore();
    }
}

/// The element's outline filled (and stroked, for strokes) with `paint`: what casts a shadow.
/// Text casts its glyphs.
fn silhouette(canvas: &Canvas, element: &Element, w: f32, h: f32, paint: &Paint, fonts: &Fonts) {
    match element {
        Element::Photo(f) => {
            draw_outline(
                canvas,
                f.mask.as_ref(),
                (0.0, 0.0, w, h),
                radii(f.radius_mm, f.corners_mm),
                paint,
            );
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
    let corners = radii(f.radius_mm, f.corners_mm);
    let adjust = f.adjust.as_ref();
    let lut = adjust
        .and_then(|a| a.active_look())
        .and_then(|id| images.look(id));
    let grade = Grade::of(adjust, lut.as_deref());
    let mask = f.mask.as_ref();
    let soft = mask.is_some_and(|m| m.is_soft());
    if soft {
        // Bounded to the frame (and its anti-aliased edge): a canvas-sized layer per frame
        // costs more than the brush itself at print size.
        let bounds = soft_bounds(w, h);
        canvas.save_layer(&SaveLayerRec::default().bounds(&bounds));
    }
    if let Some(placed) = images.placed(f.id) {
        canvas.save();
        clip_outline(canvas, mask, w, h, corners);
        draw_placed(canvas, &placed, (0.0, 0.0), grade, 1.0);
        canvas.restore();
    } else if let Some(image) = f.photo.as_ref().and_then(|p| images.image(p.id)) {
        canvas.save();
        clip_outline(canvas, mask, w, h, corners);
        draw_photo(canvas, &image, Rect::from_wh(w, h), f.crop, grade, 1.0);
        canvas.restore();
    }
    // A soft edge draws no border: a hard line round a fade or a brush edge looks wrong.
    if let Some(border) = f.border.as_ref().filter(|b| b.width_mm > 0.0 && !soft) {
        // Inside the edge: the stroke's centre line is half its width in.
        let bw = border.width_mm as f32;
        let inset = bw / 2.0;
        let mut paint = Paint::new(color4f(&border.color, 1.0), None);
        paint.set_anti_alias(true);
        paint.set_style(PaintStyle::Stroke);
        paint.set_stroke_width(bw);
        draw_outline(
            canvas,
            mask,
            (inset, inset, w - bw, h - bw),
            corners.map(|r| (r - inset).max(0.0)),
            &paint,
        );
    }
    if let Some(m) = mask.filter(|_| soft) {
        if let Some(fade) = &m.fade {
            draw_fade(canvas, fade, w, h);
        }
        if let Some(brush) = &m.brush {
            draw_brush(canvas, brush, m.shape, w, h, corners, f.id);
        }
        canvas.restore();
    }
}

fn shape(canvas: &Canvas, s: &Shape, w: f32, h: f32) {
    // A foil paints the fill, or a line's stroke, in place of its colour.
    let foil = s.foil.and_then(|f| foil_shader(f, w, h, s.id));
    let line = s.shape == ShapeKind::Line;
    let fill = s.fill.as_ref().map(|c| {
        let mut p = Paint::new(color4f(c, 1.0), None);
        p.set_anti_alias(true);
        if !line {
            p.set_shader(foil.clone());
        }
        p
    });
    let stroke = s.stroke.as_ref().map(|st| {
        let mut p = Paint::new(color4f(&st.color, 1.0), None);
        p.set_anti_alias(true);
        p.set_style(PaintStyle::Stroke);
        p.set_stroke_width(st.width_mm as f32);
        if line {
            p.set_shader(foil.clone());
        }
        p
    });
    let Some(fade) = shape_fade(s) else {
        outline(canvas, s, w, h, fill.as_ref(), stroke.as_ref());
        return;
    };
    // Bounded to the shape and the half of its outline that lies outside it.
    let line = s.stroke.as_ref().map_or(0.0, |st| st.width_mm as f32);
    let bounds = soft_bounds(w, h).with_outset((line / 2.0, line / 2.0));
    canvas.save_layer(&SaveLayerRec::default().bounds(&bounds));
    outline(canvas, s, w, h, fill.as_ref(), stroke.as_ref());
    draw_fade(canvas, fade, w, h);
    canvas.restore();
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
    let art = (s.shape == ShapeKind::Ornament)
        .then(|| s.ornament.as_deref().and_then(|id| ornaments().get(id)))
        .flatten()
        .map(|o| ornament_path(o, w, h));
    for paint in [fill, stroke].into_iter().flatten() {
        match s.shape {
            ShapeKind::Rectangle => {
                canvas.draw_rrect(
                    rounded(0.0, 0.0, w, h, radii(s.radius_mm, s.corners_mm)),
                    paint,
                );
            }
            ShapeKind::Ellipse => {
                canvas.draw_oval(Rect::from_wh(w, h), paint);
            }
            ShapeKind::Line => {
                if paint.style() == PaintStyle::Stroke {
                    canvas.draw_line((0.0, h / 2.0), (w, h / 2.0), paint);
                }
            }
            ShapeKind::Ornament => {
                if let Some(path) = &art {
                    canvas.draw_path(path, paint);
                }
            }
        }
    }
}
