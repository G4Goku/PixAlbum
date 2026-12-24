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
            pick: LayoutPick::Next
        }
    );
    assert_eq!(
        ok("layout s3 p2-hero-left"),
        DesignOp::Layout {
            spread: 3,
            pick: LayoutPick::Id("p2-hero-left".into())
        }
    );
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
        DesignOp::Text { spread, text } => (spread, text),
        other => panic!("{other:?}"),
    };
    assert_eq!(text("text s1 \"Our day\""), (1, "Our day".into()));
    assert_eq!(
        text("text s1 “Anjali & Rahul”"),
        (1, "Anjali & Rahul".into())
    );
    assert_eq!(text("text s2 Two  words"), (2, "Two  words".into()));
    assert_eq!(text("text s2 \"\""), (2, String::new()));
    assert_eq!(text("text s2 \"a\\nb\""), (2, "a\nb".into()));
    assert!(err("text s2 \"open").contains("closing quote"));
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
    // Served whole with any op Claude cannot read: about 4 characters a token.
    assert!(OPS_HELP.len() / 4 <= 200, "{} tokens", OPS_HELP.len() / 4);
}
