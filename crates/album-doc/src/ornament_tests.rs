use super::*;
use crate::element::{Element, Rect, Shape, ShapeKind};

fn rect() -> Rect {
    Rect {
        x: 10.0,
        y: 10.0,
        w: 40.0,
        h: 40.0,
    }
}

#[test]
fn the_catalogue_loads_with_every_pack() {
    let cat = ornaments();
    assert!(cat.ornaments.len() >= 12);
    for pack in [Pack::Mandala, Pack::Floral, Pack::Film] {
        assert!(cat.ornaments.iter().any(|o| o.pack == pack), "{pack:?}");
    }
    let mut ids: Vec<&str> = cat.ornaments.iter().map(|o| o.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), cat.ornaments.len(), "ids are unique");
    for o in &cat.ornaments {
        assert!(
            o.id.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
            "{}",
            o.id
        );
        assert!(o.view[0] > 0.0 && o.view[1] > 0.0, "{}", o.id);
        assert!(o.d.starts_with('M') && o.d.ends_with('Z'), "{}", o.id);
        assert!(
            o.d.chars().all(|c| "MLCZ -.0123456789".contains(c)),
            "{}",
            o.id
        );
        assert_eq!(
            o.kind == OrnamentKind::Strip,
            o.pack == Pack::Film,
            "{}",
            o.id
        );
    }
}

#[test]
fn every_foil_has_three_colours() {
    for foil in Foil::ALL {
        for c in ornaments().foil(foil) {
            crate::element::check_color(c).unwrap();
        }
    }
}

#[test]
fn an_ornament_needs_a_known_id() {
    let ok = Element::Shape(Shape::ornament(1, rect(), "lotus-mandala", "#C9A24A"));
    ok.check().unwrap();
    let mut unknown = Shape::ornament(1, rect(), "dragon", "#C9A24A");
    let err = Element::Shape(unknown.clone())
        .check()
        .unwrap_err()
        .to_string();
    assert!(err.contains("lotus-mandala"), "{err}");
    unknown.ornament = None;
    assert!(Element::Shape(unknown).check().is_err());
}

#[test]
fn foil_and_ornament_are_left_out_when_none() {
    let plain = Element::Shape(Shape::new(1, rect(), ShapeKind::Rectangle));
    let json = serde_json::to_string(&plain).unwrap();
    assert!(
        !json.contains("foil") && !json.contains("ornament"),
        "{json}"
    );
    let mut s = Shape::ornament(2, rect(), "film-35mm", "#151417");
    s.foil = Some(Foil::RoseGold);
    let json = serde_json::to_string(&Element::Shape(s.clone())).unwrap();
    assert!(json.contains(r#""foil":"roseGold""#), "{json}");
    let back: Element = serde_json::from_str(&json).unwrap();
    assert_eq!(back, Element::Shape(s));
}

#[test]
fn a_strip_draws_whole_tiles_at_its_height() {
    // 38 × 35 tiles at 10 mm high are 10.86 mm long.
    assert_eq!(strip_tiles([38.0, 35.0], 100.0, 10.0), 9);
    assert_eq!(strip_tiles([38.0, 35.0], 3.0, 10.0), 1);
    assert_eq!(strip_tiles([4.75, 6.0], 300.0, 6.0), 63);
    assert_eq!(strip_tiles([4.75, 6.0], 300.0, 0.0), 1);
}
