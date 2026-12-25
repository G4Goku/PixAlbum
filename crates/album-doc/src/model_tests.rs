use serde_json::json;

use super::*;
use crate::preset::builtin_presets;

fn spec(spreads: u32) -> NewAlbum {
    NewAlbum {
        name: " Anu & Rahul ".into(),
        event: "wedding-kerala".into(),
        style: "minimal-classic".into(),
        preset: builtin_presets()[0].clone(),
        spreads,
    }
}

#[test]
fn new_album_has_blank_spreads_with_fresh_ids() {
    let album = Album::new("abc".into(), spec(3), 1000.0).unwrap();
    assert_eq!(album.name, "Anu & Rahul");
    assert_eq!(album.schema, SCHEMA_VERSION);
    assert_eq!(
        album.spreads.iter().map(|s| s.id).collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert_eq!(album.next_id, 4);
    assert_eq!(album.revision, 0);
    assert!(album.spreads.iter().all(|s| s.elements.is_empty()));
    album.check().unwrap();
}

#[test]
fn new_album_refuses_bad_requests() {
    let empty_name = NewAlbum {
        name: "  ".into(),
        ..spec(3)
    };
    assert!(Album::new("a".into(), empty_name, 0.0).is_err());
    assert!(Album::new("a".into(), spec(0), 0.0).is_err());
    assert!(Album::new("a".into(), spec(MAX_SPREADS as u32 + 1), 0.0).is_err());
    let mut bad_preset = spec(2);
    bad_preset.preset.dpi = 5;
    assert!(Album::new("a".into(), bad_preset, 0.0).is_err());
}

#[test]
fn take_id_counts_up() {
    let mut album = Album::new("a".into(), spec(2), 0.0).unwrap();
    assert_eq!(album.take_id(), 3);
    assert_eq!(album.take_id(), 4);
    assert_eq!(album.next_id, 5);
}

#[test]
fn check_finds_repeated_and_stray_ids() {
    let mut album = Album::new("a".into(), spec(3), 0.0).unwrap();
    album.spreads[2].id = 1;
    assert!(album.check().unwrap_err().to_string().contains("id 1"));
    album.spreads[2].id = 9;
    assert!(album.check().unwrap_err().to_string().contains("id 9"));
}

#[test]
fn json_shape_is_tagged_and_compact() {
    let mut spread = Spread::blank(7);
    let rect = Rect {
        x: 1.0,
        y: 2.0,
        w: 3.0,
        h: 4.0,
    };
    spread
        .elements
        .push(Element::Shape(Shape::new(8, rect, ShapeKind::Line)));
    let value = serde_json::to_value(&spread).unwrap();
    assert_eq!(
        value["background"],
        json!({ "kind": "color", "color": "#FFFFFF" })
    );
    assert_eq!(value["elements"][0]["kind"], "shape");
    assert_eq!(value["elements"][0]["shape"], "line");
    assert!(
        value.get("template").is_none(),
        "unset template is left out"
    );
}

#[test]
fn missing_optional_fields_take_defaults() {
    let frame: Element = serde_json::from_value(json!({
        "kind": "photo", "id": 3, "rect": { "x": 0, "y": 0, "w": 10, "h": 10 }
    }))
    .unwrap();
    let Element::Photo(frame) = frame else {
        panic!("a photo frame")
    };
    assert_eq!(frame.crop, Crop::default());
    assert_eq!(frame.opacity, 1.0);
    assert_eq!(frame.photo, None);
    assert_eq!(frame.adjust, None);
}

#[test]
fn adjustments_are_written_only_when_set() {
    let rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 10.0,
        h: 10.0,
    };
    let mut frame = PhotoFrame::new(3, rect);
    let plain = serde_json::to_value(Element::Photo(frame.clone())).unwrap();
    assert!(plain.get("adjust").is_none(), "no adjustments, no key");

    frame.adjust = Some(crate::Adjust {
        exposure: 0.5,
        mono: true,
        ..crate::Adjust::default()
    });
    let value = serde_json::to_value(Element::Photo(frame.clone())).unwrap();
    assert_eq!(
        value["adjust"],
        json!({ "exposure": 0.5, "contrast": 0.0, "warmth": 0.0, "saturation": 0.0, "mono": true, "lookAmount": 100.0 })
    );
    let back: Element = serde_json::from_value(value).unwrap();
    assert_eq!(back, Element::Photo(frame.clone()));
    back.check().unwrap();

    frame.adjust = Some(crate::Adjust {
        warmth: 140.0,
        ..crate::Adjust::default()
    });
    assert!(Element::Photo(frame).check().is_err());
}
