use album_doc::{Blend, Brush, Fade, FadeEdge, MaskShape, TextAlign};
use album_layout::Side;

use super::*;

fn ok(text: &str) -> DesignOp {
    parse_op(text).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn err(text: &str) -> String {
    parse_op(text).unwrap_err().to_string()
}

#[test]
fn reads_every_op() {
    assert_eq!(ok("swap p12 p0040"), DesignOp::Swap(12, 40));
    assert_eq!(
        ok("Replace P12 p55"),
        DesignOp::Replace { old: 12, new: 55 }
    );
    assert_eq!(
        ok("add s3 p55 p56"),
        DesignOp::Add {
            spread: 3,
            photos: vec![55, 56]
        }
    );
    assert_eq!(ok("remove p7"), DesignOp::Remove(7));
    assert_eq!(
        ok("layout s3 next"),
        DesignOp::Layout {
            spread: 3,
            pick: LayoutPick::Next,
            plain: false,
        }
    );
    assert_eq!(
        ok("layout s3 p2-hero-left"),
        DesignOp::Layout {
            spread: 3,
            pick: LayoutPick::Id("p2-hero-left".into()),
            plain: false,
        }
    );
    assert_eq!(
        ok("layout s3 a05-corner-drift plain"),
        DesignOp::Layout {
            spread: 3,
            pick: LayoutPick::Id("a05-corner-drift".into()),
            plain: true,
        }
    );
    assert!(parse_op("layout s3 a05-corner-drift fancy").is_err());
    assert_eq!(
        ok("background s2 #1e1e1e"),
        DesignOp::Background {
            spread: 2,
            texture: None,
            color: "#1E1E1E".into()
        }
    );
    assert_eq!(
        ok("background s2 linen 3B0F1A"),
        DesignOp::Background {
            spread: 2,
            texture: Some(Texture::Linen),
            color: "#3B0F1A".into()
        }
    );
    assert_eq!(ok("move s3 5"), DesignOp::Move { spread: 3, to: 5 });
    assert_eq!(ok("insert 4"), DesignOp::Insert { at: 4 });
    assert_eq!(
        ok("delete s3 s5"),
        DesignOp::Delete {
            spreads: vec![3, 5]
        }
    );
    assert_eq!(
        ok("style royal-heritage"),
        DesignOp::Style("royal-heritage".into())
    );
    assert!(ok("undo").alone() && ok("redo").alone() && ok("help").alone());
    assert!(!ok("insert 1").alone());
}

#[test]
fn reads_text_with_or_without_quotes() {
    let text = |t: &str| match ok(t) {
        DesignOp::Text {
            spread,
            target: TextTarget::First,
            text: Some(text),
            look,
        } if look.is_empty() => (spread, text),
        other => panic!("{other:?}"),
    };
    assert_eq!(text("text s1 \"Our day\""), (1, "Our day".into()));
    assert_eq!(
        text("text s1 “Anjali & Rahul”"),
        (1, "Anjali & Rahul".into())
    );
    assert_eq!(text("text s2 Two  words"), (2, "Two words".into()));
    assert_eq!(text("text s2 \"\""), (2, String::new()));
    assert_eq!(text("text s2 \"a\\nb\""), (2, "a\nb".into()));
    assert!(err("text s2 \"open").contains("not closed"));
}

#[test]
fn reads_text_targets_and_looks() {
    assert_eq!(
        ok("text s3 2 \"With love\" font=\"Great Vibes\" size=36 color=c9a227 align=center"),
        DesignOp::Text {
            spread: 3,
            target: TextTarget::Nth(2),
            text: Some("With love".into()),
            look: TextLook {
                font: Some("Great Vibes".into()),
                size_pt: Some(36.0),
                color: Some("#C9A227".into()),
                align: Some(TextAlign::Center),
            },
        }
    );
    assert_eq!(
        ok("text s3 add \"Est. 2026\" at=top"),
        DesignOp::Text {
            spread: 3,
            target: TextTarget::Add {
                at: Side::Top,
                over: false
            },
            text: Some("Est. 2026".into()),
            look: TextLook::default(),
        }
    );
    let add = ok("text s3 add \"Est. 2026\"");
    assert!(matches!(
        add,
        DesignOp::Text {
            target: TextTarget::Add {
                at: Side::Bottom,
                over: false
            },
            ..
        }
    ));
    let over = ok("text s3 add \"Forever\" on=photos at=bottom");
    assert!(matches!(
        over,
        DesignOp::Text {
            target: TextTarget::Add {
                at: Side::Bottom,
                over: true
            },
            ..
        }
    ));
    assert!(err("text s3 add \"x\" on=frames").contains("on=photos"));
    assert!(err("text s3 \"x\" on=photos").contains("goes with add"));
    assert!(err("text s3 \"Our day\" big").contains("Only one text"));
    // A look alone restyles the box.
    let look = ok("text s1 size=48");
    assert!(matches!(look, DesignOp::Text { text: None, .. }));
    assert!(err("text s1").contains("Give the text"));
    assert!(err("text s1 add size=20").contains("what to add"));
    assert!(err("text s1 \"x\" at=top").contains("goes with add"));
    assert!(err("text s1 \"x\" size=900").contains("4 to 200"));
    assert!(err("text s1 \"x\" weight=700").contains("not weight="));
    assert!(err("text s1 0 \"x\"").contains("count from 1"));
}

#[test]
fn reads_photos_hero_crop_and_frames() {
    assert_eq!(
        ok("photos s3 p12 p40"),
        DesignOp::Photos {
            spread: 3,
            photos: vec![12, 40]
        }
    );
    assert_eq!(
        ok("hero s3 p12"),
        DesignOp::Hero {
            spread: 3,
            photo: 12
        }
    );
    assert_eq!(
        ok("crop p12 1.6 0.4 0.3"),
        DesignOp::Crop {
            photo: 12,
            crop: CropSet::Set {
                zoom: 1.6,
                centre: Some((0.4, 0.3))
            }
        }
    );
    assert_eq!(
        ok("crop p12 2"),
        DesignOp::Crop {
            photo: 12,
            crop: CropSet::Set {
                zoom: 2.0,
                centre: None
            }
        }
    );
    assert_eq!(
        ok("crop p12 AUTO"),
        DesignOp::Crop {
            photo: 12,
            crop: CropSet::Auto
        }
    );
    assert!(err("crop p12 0.5").contains("1 to 4"));
    assert!(err("crop p12 1.5 1.2 0.5").contains("0 to 1"));
    let DesignOp::Frames { target, look } = ok("frames s3 border 0.5 #c9a227 radius 2 shadow soft")
    else {
        panic!("not frames");
    };
    assert_eq!(target, AdjustTarget::Spreads(Spreads::One(3)));
    let border = look.border.unwrap().unwrap();
    assert_eq!((border.width_mm, border.color.as_str()), (0.5, "#C9A227"));
    assert_eq!(look.corners_mm, Some([2.0; 4]));
    assert_eq!(look.shadow.unwrap().unwrap().opacity, 0.35);
    let DesignOp::Frames { target, look } = ok("frames s* plain") else {
        panic!("not frames");
    };
    assert_eq!(target, AdjustTarget::Spreads(Spreads::All));
    assert_eq!(
        look,
        FrameLook {
            border: Some(None),
            corners_mm: Some([0.0; 4]),
            shadow: Some(None),
            shape: Some(MaskShape::Rect),
            fade: Some(None),
            brush: Some(None),
            blend: Some(Blend::Normal),
        }
    );
    let DesignOp::Frames { look, .. } = ok("frames p3 brush 35 shape oval") else {
        panic!("not frames");
    };
    assert_eq!(look.brush, Some(Some(Brush { size: 0.35 })));
    assert_eq!(look.shape, Some(MaskShape::Oval));
    let DesignOp::Frames { look, .. } = ok("frames s* brush none") else {
        panic!("not frames");
    };
    assert_eq!(look.brush, Some(None));
    let DesignOp::Frames { look, .. } =
        ok("frames s2 radius 8 0 8 0.5 shape round-left fade ends 40")
    else {
        panic!("not frames");
    };
    assert_eq!(look.corners_mm, Some([8.0, 0.0, 8.0, 0.5]));
    assert_eq!(look.shape, Some(MaskShape::RoundLeft));
    assert_eq!(look.fade.unwrap().unwrap().edge, FadeEdge::Ends);
    assert!(err("frames s2 radius 8 0").contains("clockwise"));
    assert!(err("frames p3 brush").contains("brush none"));
    assert!(err("frames p3 brush wide").contains("brush none"));
    assert!(err("frames p3 brush 120").contains("5 to 100"));
    let DesignOp::Frames { target, look } =
        ok("frames p12 shape Oval fade edges 30 blend soft-light")
    else {
        panic!("not frames");
    };
    assert_eq!(target, AdjustTarget::Photo(12));
    assert_eq!(look.shape, Some(MaskShape::Oval));
    assert_eq!(
        look.fade,
        Some(Some(Fade {
            edge: FadeEdge::Edges,
            size: 0.3
        }))
    );
    assert_eq!(look.blend, Some(Blend::SoftLight));
    let DesignOp::Frames { look, .. } = ok("frames s2 fade none shape rectangle") else {
        panic!("not frames");
    };
    assert_eq!((look.fade, look.shape), (Some(None), Some(MaskShape::Rect)));
    assert!(err("frames p12 shape star").contains("oval"));
    assert!(err("frames p12 fade middle 40").contains("edges"));
    assert!(err("frames p12 fade left").contains("fade none"));
    assert!(err("frames p12 fade left 2").contains("5 to 100"));
    assert!(err("frames p12 blend dodge").contains("multiply"));
    assert!(err("frames s3").contains("what to change"));
    assert!(err("frames s3 glow").contains("not \"glow\""));
    assert!(err("frames s3 shadow huge").contains("soft, strong or none"));
    assert!(err("frames s3 border 0.5").contains("border none"));
}

#[test]
fn says_what_is_wrong() {
    assert!(err("swap p12").contains("Cannot read"));
    assert!(err("swap 12 p40").contains("photo id"));
    assert!(err("add 3 p55").contains("spread"));
    assert!(err("background s1 red").contains("colour"));
    assert!(err("background s1 silk #000000").contains("texture"));
    assert!(err("move s0 2").contains("spread"));
    assert!(err("frobnicate").contains("Cannot read"));
}

#[test]
fn help_stays_short() {
    // Served whole with any op Claude cannot read: about 4 characters a token. 450 since the
    // ornament op (10.5); served only on a failed op and as a resource.
    assert!(OPS_HELP.len() / 4 <= 450, "{} tokens", OPS_HELP.len() / 4);
}

#[test]
fn adjust_reads_targets_values_and_words() {
    let DesignOp::Adjust { target, set } = ok("adjust p12 exposure=+0.5 warmth=-20 bw") else {
        panic!("an adjust op")
    };
    assert_eq!(target, AdjustTarget::Photo(12));
    assert_eq!(
        set,
        AdjustSet {
            exposure: Some(0.5),
            warmth: Some(-20.0),
            mono: Some(true),
            ..AdjustSet::default()
        }
    );
    assert!(matches!(
        ok("adjust s3 color"),
        DesignOp::Adjust {
            target: AdjustTarget::Spreads(Spreads::One(3)),
            set: AdjustSet {
                mono: Some(false),
                ..
            }
        }
    ));
    assert!(matches!(
        ok("adjust s* none"),
        DesignOp::Adjust {
            target: AdjustTarget::Spreads(Spreads::All),
            set: AdjustSet { reset: true, .. }
        }
    ));
    assert!(err("adjust p12 exposure=3").contains("from -2 to 2"));
    assert!(err("adjust p12 contrast=lots").contains("from -100 to 100"));
    assert!(err("adjust p12 glow=10").contains("No adjustment glow"));
    assert!(err("adjust p12").contains("what to change"));
    assert!(err("adjust").contains("which photos"));
}

#[test]
fn adjust_set_comes_back_to_none_when_neutral() {
    let warm = AdjustSet {
        warmth: Some(30.0),
        ..AdjustSet::default()
    }
    .apply(None)
    .unwrap();
    assert_eq!(warm.warmth, 30.0);
    let mono = AdjustSet {
        mono: Some(true),
        ..AdjustSet::default()
    }
    .apply(Some(warm))
    .unwrap();
    assert!(mono.mono && mono.warmth == 30.0, "other values stay");
    let mono_too = mono.clone();
    let back = AdjustSet {
        warmth: Some(0.0),
        mono: Some(false),
        ..AdjustSet::default()
    };
    assert_eq!(back.apply(Some(mono)), None);
    let reset = AdjustSet {
        reset: true,
        ..AdjustSet::default()
    };
    assert_eq!(reset.apply(Some(mono_too)), None);
}

#[test]
fn adjust_reads_looks_and_their_amount() {
    let DesignOp::Adjust { set, .. } = ok("adjust s4 look=Golden-Hour amount=70") else {
        panic!("an adjust op")
    };
    assert_eq!(set.look, Some(Some("golden-hour".into())));
    assert_eq!(set.amount, Some(70.0));
    let film = set.apply(None).unwrap();
    assert_eq!(
        (film.look.as_deref(), film.look_amount),
        (Some("golden-hour"), 70.0)
    );
    let DesignOp::Adjust { set: off, .. } = ok("adjust p3 look=none") else {
        panic!("an adjust op")
    };
    assert_eq!(off.look, Some(None));
    assert_eq!(
        off.apply(Some(film)),
        None,
        "no look and nothing else: neutral"
    );
    let e = err("adjust p3 look=te_al");
    assert!(e.contains("looks are ids like warm-film"), "{e}");
    assert!(
        matches!(ok("adjust p3 look=my-grade"), DesignOp::Adjust { .. }),
        "checked when run"
    );
    assert!(err("adjust p3 amount=150").contains("from 0 to 100"));
    assert!(err("adjust p3 amount=-5").contains("from 0 to 100"));
}

#[test]
fn the_ops_help_names_every_look() {
    for info in album_doc::builtin_looks() {
        assert!(
            OPS_HELP.contains(&info.id),
            "{} is not in OPS_HELP",
            info.id
        );
    }
}
