//! The brush-edge scene: spread 18 (dry-brush edges on every mask shape, sizes, with a fade).

use album_doc::{Brush, Crop, Element, Fade, FadeEdge, FrameMask, MaskShape, PhotoFrame, Texture};

use super::{Builder, rect, shadow, stroke, texture};

fn brushed(f: &mut PhotoFrame, shape: MaskShape, size: f64) {
    f.mask = Some(FrameMask {
        shape,
        fade: None,
        brush: Some(Brush { size }),
    });
}

pub(super) fn brush_edges(b: &mut Builder, index: usize) {
    let fill = Crop::default();
    // Left page: a wide rect with a thin brush, a tall rect with a wide one, an oval.
    let mut wide = b.frame(rect(6.0, 6.0, 44.0, 26.0), 1, fill);
    brushed(&mut wide, MaskShape::Rect, 0.25);
    let mut tall = b.frame(rect(54.0, 6.0, 22.0, 50.0), 2, fill);
    brushed(&mut tall, MaskShape::Rect, 0.7);
    let mut oval = b.frame(rect(6.0, 35.0, 44.0, 22.0), 2, fill);
    brushed(&mut oval, MaskShape::Oval, 0.4);

    // Right page: an arch with a border and a shadow (neither drawn), a circle, a brush with a
    // fade, and a plain frame to compare.
    let mut arch = b.frame(rect(84.0, 6.0, 26.0, 50.0), 1, fill);
    brushed(&mut arch, MaskShape::Arch, 0.35);
    arch.border = stroke(1.0, "#F7F1EB");
    arch.shadow = shadow(1.5);
    let mut circle = b.frame(rect(114.0, 6.0, 40.0, 24.0), 2, fill);
    brushed(&mut circle, MaskShape::Circle, 0.5);
    let mut faded = b.frame(rect(114.0, 33.0, 22.0, 23.0), 1, fill);
    brushed(&mut faded, MaskShape::Rect, 0.3);
    if let Some(m) = faded.mask.as_mut() {
        m.fade = Some(Fade {
            edge: FadeEdge::Bottom,
            size: 0.5,
        });
    }
    let plain = b.frame(rect(139.0, 33.0, 15.0, 23.0), 2, fill);

    let elements = vec![
        Element::Photo(wide),
        Element::Photo(tall),
        Element::Photo(oval),
        Element::Photo(arch),
        Element::Photo(circle),
        Element::Photo(faded),
        Element::Photo(plain),
    ];
    b.set(index, texture(Texture::Paper), elements);
}
