use super::*;

fn round_trip(text: &str) -> String {
    Node::parse(text).unwrap().to_string()
}

#[test]
fn notation_reads_and_prints_back() {
    for text in [
        "S",
        "H!",
        "S^",
        "row(H!:2, col(S, S))",
        "col(_, row(_, H:6, _):6, _)",
        "row(S:0.5, S:2.25, S)",
    ] {
        assert_eq!(round_trip(text), text);
    }
    assert_eq!(round_trip(" row( S ,S:1 ) "), "row(S, S)");
}

#[test]
fn slots_roles_and_bleeds() {
    let node = Node::parse("row(H!:2, col(S^, _, S))").unwrap();
    assert_eq!(node.slots(), 3);
    let Node::Row(parts) = &node else {
        panic!("a row")
    };
    assert_eq!(parts[0].weight, 2.0);
    assert_eq!(
        parts[0].node,
        Node::Slot {
            role: Role::Hero,
            bleed: Bleed::All
        }
    );
    let Node::Col(inner) = &parts[1].node else {
        panic!("a column")
    };
    assert_eq!(
        inner[0].node,
        Node::Slot {
            role: Role::Normal,
            bleed: Bleed::Outer
        }
    );
    assert_eq!(inner[1].node, Node::Space);
}

#[test]
fn mirroring_reverses_rows_at_every_level() {
    let node = Node::parse("row(H:2, col(S, row(S, _)))").unwrap();
    assert_eq!(node.mirrored().to_string(), "row(col(S, row(_, S)), H:2)");
    assert_eq!(node.mirrored().mirrored(), node);
    let col = Node::parse("col(H, S)").unwrap();
    assert_eq!(col.mirrored(), col);
}

#[test]
fn bad_notation_is_refused() {
    for (text, why) in [
        ("", "expected S"),
        ("row(S)", "two parts"),
        ("S S", "unexpected text"),
        ("S:2", "a weight needs"),
        ("row(S, X)", "expected S"),
        ("row(S, S", "expected , or )"),
        ("row(S:0, S)", "a weight is"),
        ("row(S:21, S)", "a weight is"),
        ("row(S:-1, S)", "a weight is"),
        ("row(S:1.2.3, S)", "a weight is"),
    ] {
        let err = Node::parse(text).unwrap_err().to_string();
        assert!(err.contains(why), "{text:?}: {err}");
    }
}

#[test]
fn specs_refuse_unknown_fields() {
    let ok: LayoutSpec =
        serde_json::from_str(r#"{"id": "a", "scope": "page", "layout": "S"}"#).unwrap();
    assert_eq!(ok.scope, Scope::Page);
    assert!(!ok.fold);
    let bad = serde_json::from_str::<LayoutSpec>(r#"{"id": "a", "scope": "page", "lay": "S"}"#);
    assert!(bad.is_err());
}

#[test]
fn styles_limit_where_a_layout_is_offered() {
    let mut layout = Layout {
        id: "a".into(),
        scope: Scope::Page,
        parts: Parts::Whole(Node::parse("S").unwrap()),
        fold: false,
        photos: 1,
        styles: vec![],
        page: None,
        decor: Vec::new(),
        patterns: Vec::new(),
    };
    assert!(layout.suits("fine-art"));
    layout.styles = vec!["editorial".into()];
    assert!(layout.suits("editorial"));
    assert!(!layout.suits("fine-art"));
}
