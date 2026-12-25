//! The mask and blend scene: spread 17 (shape masks, fades, blend modes on every kind).

use album_doc::{
    Blend, Crop, Element, Fade, FadeEdge, FrameMask, MaskShape, PhotoFrame, ShapeKind, Texture,
};

use super::{Builder, rect, shadow, stroke, texture};

fn masked(f: &mut PhotoFrame, shape: MaskShape, fade: Option<(FadeEdge, f64)>) {
    f.mask = Some(FrameMask {
        shape,
        fade: fade.map(|(edge, size)| Fade { edge, size }),
        brush: None,
    });
}

pub(super) fn masks_blends(b: &mut Builder, index: usize) {
    let fill = Crop::default();
    // Left page: an oval with a border and a shadow, a circle, an arch, a soft-light photo.
    let mut oval = b.frame(rect(6.0, 6.0, 28.0, 36.0), 1, fill);
    masked(&mut oval, MaskShape::Oval, None);
    oval.border = stroke(1.0, "#F7F1EB");
    oval.shadow = shadow(1.5);
    let mut circle = b.frame(rect(38.0, 6.0, 36.0, 24.0), 2, fill);
    masked(&mut circle, MaskShape::Circle, None);
    let mut arch = b.frame(rect(38.0, 33.0, 20.0, 24.0), 1, fill);
    masked(&mut arch, MaskShape::Arch, None);
    arch.border = stroke(0.6, "#C9A24A");
    let mut soft = b.frame(rect(60.0, 33.0, 16.0, 24.0), 2, fill);
    soft.blend = Blend::SoftLight;
    let mut low = b.frame(rect(6.0, 45.0, 28.0, 12.0), 2, fill);
    masked(&mut low, MaskShape::Rect, Some((FadeEdge::Top, 0.5)));
    low.radius_mm = 3.0;

    // Right page: fades (the shadow of a fading frame is not drawn), multiply, screen, overlay.
    let mut left = b.frame(rect(84.0, 6.0, 34.0, 26.0), 2, fill);
    masked(&mut left, MaskShape::Rect, Some((FadeEdge::Left, 0.6)));
    left.shadow = shadow(1.5);
    let mut edges = b.frame(rect(122.0, 6.0, 32.0, 26.0), 1, fill);
    masked(&mut edges, MaskShape::Oval, Some((FadeEdge::Edges, 0.5)));
    let under = b.frame(rect(84.0, 36.0, 40.0, 20.0), 1, fill);
    let mut gold = b.shape(rect(96.0, 40.0, 30.0, 14.0), ShapeKind::Rectangle);
    gold.fill = Some("#C9A24A".into());
    gold.blend = Blend::Multiply;
    let mut plum = b.shape(rect(128.0, 36.0, 28.0, 20.0), ShapeKind::Rectangle);
    plum.fill = Some("#3B0F1A".into());
    let mut love = b.text(
        rect(128.0, 38.0, 28.0, 14.0),
        "Love",
        "Cormorant Garamond",
        20.0,
    );
    love.color = "#7A5A2E".into();
    love.blend = Blend::Screen;
    let mut dot = b.shape(rect(140.0, 42.0, 14.0, 14.0), ShapeKind::Ellipse);
    dot.fill = Some("#2F6F73".into());
    dot.blend = Blend::Overlay;
    dot.opacity = 0.8;

    let elements = vec![
        Element::Photo(oval),
        Element::Photo(circle),
        Element::Photo(arch),
        Element::Photo(soft),
        Element::Photo(low),
        Element::Photo(left),
        Element::Photo(edges),
        Element::Photo(under),
        Element::Shape(gold),
        Element::Shape(plum),
        Element::Text(love),
        Element::Shape(dot),
    ];
    b.set(index, texture(Texture::Linen), elements);
}
