//! The edges scene: spread 20 (corners each with its own radius, shapes that fade, fades on two
//! opposite sides, the round-sided and wave frames, with a border, a shadow and a brush edge).

use album_doc::{
    Brush, Crop, Element, Fade, FadeEdge, FrameMask, MaskShape, PhotoFrame, ShapeKind, Texture,
};

use super::{Builder, rect, shadow, stroke, texture};

fn cut(f: &mut PhotoFrame, shape: MaskShape, fade: Option<(FadeEdge, f64)>) {
    f.mask = Some(FrameMask {
        shape,
        fade: fade.map(|(edge, size)| Fade { edge, size }),
        brush: None,
    });
}

pub(super) fn edges_corners(b: &mut Builder, index: usize) {
    let fill = Crop::default();
    // Left page: a frame with a border and three radii (the last pair too big for its side), the
    // round sides, a lens with a shadow, a wave.
    let mut corners = b.frame(rect(5.0, 5.0, 34.0, 22.0), 1, fill);
    corners.corners_mm = Some([12.0, 0.0, 20.0, 5.0]);
    corners.border = stroke(1.2, "#FFFFFF");
    corners.shadow = shadow(2.0);
    let mut left = b.frame(rect(43.0, 5.0, 16.0, 26.0), 2, fill);
    cut(&mut left, MaskShape::RoundLeft, None);
    left.border = stroke(0.8, "#F7F1EB");
    let mut right = b.frame(rect(60.0, 5.0, 16.0, 26.0), 2, fill);
    cut(&mut right, MaskShape::RoundRight, None);
    let mut lens = b.frame(rect(5.0, 33.0, 22.0, 23.0), 1, fill);
    cut(&mut lens, MaskShape::Lens, None);
    lens.shadow = shadow(2.0);
    let mut wave = b.frame(rect(31.0, 35.0, 45.0, 21.0), 2, fill);
    cut(&mut wave, MaskShape::Wave, None);
    wave.border = stroke(0.6, "#FFFFFF");

    // Right page: a photo under a block that fades at both sides, one that fades at the bottom
    // with an outline, a dark corner-cut block, a faded ellipse, a photo fading at both ends and
    // brushed new shapes.
    let mut under = b.frame(rect(84.0, 5.0, 44.0, 24.0), 1, fill);
    cut(&mut under, MaskShape::Rect, Some((FadeEdge::Sides, 0.6)));
    let mut block = b.shape(rect(86.0, 12.0, 40.0, 10.0), ShapeKind::Rectangle);
    block.fill = Some("#1E1408".into());
    block.opacity = 0.7;
    block.shadow = shadow(3.0);
    block.fade = Some(Fade {
        edge: FadeEdge::Sides,
        size: 1.0,
    });
    let mut down = b.shape(rect(132.0, 5.0, 22.0, 24.0), ShapeKind::Rectangle);
    down.fill = Some("#2F6F73".into());
    down.stroke = stroke(1.0, "#1E1408");
    down.corners_mm = Some([8.0, 8.0, 0.0, 0.0]);
    down.fade = Some(Fade {
        edge: FadeEdge::Bottom,
        size: 0.8,
    });
    let mut half = b.shape(rect(84.0, 33.0, 14.0, 23.0), ShapeKind::Rectangle);
    half.fill = Some("#8C3B2E".into());
    half.corners_mm = Some([0.0, 11.5, 11.5, 0.0]);
    let mut glow = b.shape(rect(100.0, 33.0, 16.0, 12.0), ShapeKind::Ellipse);
    glow.fill = Some("#C9A227".into());
    glow.fade = Some(Fade {
        edge: FadeEdge::Edges,
        size: 0.7,
    });
    let mut ends = b.frame(rect(100.0, 46.0, 16.0, 11.0), 2, fill);
    cut(&mut ends, MaskShape::Rect, Some((FadeEdge::Ends, 0.7)));
    let brush = Some(Brush { size: 0.3 });
    let mut brushed: Vec<Element> = [
        (MaskShape::Lens, [120.0, 33.0, 15.0, 23.0]),
        (MaskShape::Wave, [137.0, 33.0, 18.0, 11.0]),
        (MaskShape::Rect, [137.0, 46.0, 18.0, 10.0]),
    ]
    .into_iter()
    .map(|(shape, [x, y, w, h])| {
        let mut f = b.frame(rect(x, y, w, h), 1, fill);
        f.mask = Some(FrameMask {
            shape,
            fade: None,
            brush,
        });
        f.corners_mm = Some([5.0, 0.0, 5.0, 0.0]);
        Element::Photo(f)
    })
    .collect();

    let mut elements = vec![
        Element::Photo(corners),
        Element::Photo(left),
        Element::Photo(right),
        Element::Photo(lens),
        Element::Photo(wave),
        Element::Photo(under),
        Element::Shape(block),
        Element::Shape(down),
        Element::Shape(half),
        Element::Shape(glow),
        Element::Photo(ends),
    ];
    elements.append(&mut brushed);
    b.set(index, texture(Texture::Paper), elements);
}
