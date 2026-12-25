use super::*;
use crate::element::{Element, PhotoFrame, Rect};

fn frame() -> PhotoFrame {
    PhotoFrame::new(
        1,
        Rect {
            x: 0.0,
            y: 0.0,
            w: 40.0,
            h: 30.0,
        },
    )
}

#[test]
fn unset_masks_and_normal_blends_stay_out_of_the_file() {
    let json = serde_json::to_value(Element::Photo(frame())).unwrap();
    assert!(json.get("mask").is_none() && json.get("blend").is_none());
    let read: Element = serde_json::from_value(json).unwrap();
    assert_eq!(read, Element::Photo(frame()));
}

#[test]
fn masks_and_blends_round_trip() {
    let mut f = frame();
    f.mask = Some(FrameMask {
        shape: MaskShape::Arch,
        fade: Some(Fade {
            edge: FadeEdge::Edges,
            size: 0.3,
        }),
        brush: Some(Brush { size: 0.4 }),
    });
    f.blend = Blend::SoftLight;
    let json = serde_json::to_value(Element::Photo(f.clone())).unwrap();
    assert_eq!(
        json["mask"],
        serde_json::json!({"shape": "arch", "fade": {"edge": "edges", "size": 0.3}, "brush": {"size": 0.4}})
    );
    assert_eq!(json["blend"], "softLight");
    let read: Element = serde_json::from_value(json).unwrap();
    assert_eq!(read, Element::Photo(f));
    let oval_only = FrameMask {
        shape: MaskShape::Oval,
        ..FrameMask::default()
    };
    assert_eq!(
        serde_json::to_value(oval_only).unwrap(),
        serde_json::json!({"shape": "oval"})
    );
    assert!(FrameMask::default().is_plain() && !oval_only.is_plain());
    let brushed = FrameMask {
        brush: Some(Brush { size: 0.2 }),
        ..FrameMask::default()
    };
    assert!(!brushed.is_plain() && brushed.is_soft() && !oval_only.is_soft());
}

#[test]
fn a_fade_too_small_or_too_large_is_refused() {
    for size in [0.0, 0.01, 1.5, f64::NAN] {
        let mut f = frame();
        f.mask = Some(FrameMask {
            shape: MaskShape::Rect,
            fade: Some(Fade {
                edge: FadeEdge::Left,
                size,
            }),
            brush: None,
        });
        assert!(Element::Photo(f).check().is_err(), "{size}");
    }
}

#[test]
fn a_brush_too_small_or_too_large_is_refused() {
    for (size, ok) in [
        (0.01, false),
        (1.2, false),
        (f64::NAN, false),
        (0.05, true),
        (1.0, true),
    ] {
        let mut f = frame();
        f.mask = Some(FrameMask {
            brush: Some(Brush { size }),
            ..FrameMask::default()
        });
        assert_eq!(Element::Photo(f).check().is_ok(), ok, "{size}");
    }
}

#[test]
fn unknown_words_do_not_parse() {
    let bad = serde_json::json!({"kind": "photo", "id": 1, "rect": {"x": 0, "y": 0, "w": 1, "h": 1}, "blend": "dissolve"});
    assert!(serde_json::from_value::<Element>(bad).is_err());
}
