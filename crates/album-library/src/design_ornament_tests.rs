use album_doc::{Element, Foil, Shape, ShapeKind};
use album_layout::Side;

use super::tests::{applied, blank, catalog, failed, filled, run};
use crate::design_ops::{DesignOp, OrnamentAdd, parse_op};

fn ornaments_of(album: &album_doc::Album, index: usize) -> Vec<Shape> {
    album.spreads[index]
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::Shape(s) if s.shape == ShapeKind::Ornament => Some(s.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn reads_the_ornament_op() {
    assert_eq!(
        parse_op("ornament s3 Lotus-Mandala at=top size=40 foil=rose-gold color=#c9a227").unwrap(),
        DesignOp::Ornament {
            spread: 3,
            add: Some(OrnamentAdd {
                id: "lotus-mandala".into(),
                at: Side::Top,
                size_mm: Some(40.0),
                foil: Some(Some(Foil::RoseGold)),
                color: Some("#C9A227".into()),
            }),
        }
    );
    let DesignOp::Ornament {
        add: Some(plain), ..
    } = parse_op("ornament s1 film-35mm foil=none").unwrap()
    else {
        panic!("an ornament op")
    };
    assert_eq!((plain.at, plain.foil), (Side::Middle, Some(None)));
    assert_eq!(
        parse_op("ornament s2 clear").unwrap(),
        DesignOp::Ornament {
            spread: 2,
            add: None
        }
    );
    let err = |t: &str| parse_op(t).unwrap_err().to_string();
    let e = err("ornament s3 dragon");
    assert!(
        e.contains("lotus-mandala") && e.contains("frame-rule"),
        "{e}"
    );
    assert!(err("ornament s3 lotus-mandala foil=copper").contains("rose-gold"));
    assert!(err("ornament s3 lotus-mandala size=2").contains("from 5 to 400"));
    assert!(err("ornament s3 lotus-mandala at=up").contains("top, bottom"));
    assert!(err("ornament s3 lotus-mandala fill=#FFFFFF").contains("not fill="));
    assert!(err("ornament s3").contains("ornament s3 clear"));
    assert!(err("ornament s3 clear now").contains("ornament s3 clear"));
}

#[test]
fn places_an_ornament_in_the_free_space_in_gold() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let designed = run(
        &catalog,
        &album,
        &["ornament s1 lotus-mandala at=top size=50"],
    );
    assert_eq!(designed.edits.len(), 1, "one undo step");
    let after = applied(&album, &designed);
    let [o] = ornaments_of(&after, 0).try_into().unwrap();
    assert_eq!(o.ornament.as_deref(), Some("lotus-mandala"));
    assert_eq!(o.foil, Some(Foil::Gold));
    assert_eq!(o.fill.as_deref(), Some("#C9A24A"));
    assert!(
        (o.rect.w - 50.0).abs() < 1e-9 && (o.rect.h - 50.0).abs() < 1e-9,
        "{:?}",
        o.rect
    );
    // At the top of a page, centred across it, inside the safe area.
    let page = album.preset.page.w;
    let centre = o.rect.x + o.rect.w / 2.0;
    assert!(
        (centre - page / 2.0).abs() < 1.0 || (centre - 1.5 * page).abs() < 1.0,
        "{:?}",
        o.rect
    );
    assert!(o.rect.y > 0.0 && o.rect.y < 40.0, "{:?}", o.rect);

    // A divider starts wide: 60 % of a page at most.
    let divider = run(&catalog, &album, &["ornament s1 scroll-divider at=bottom"]);
    let d = ornaments_of(&applied(&album, &divider), 0).pop().unwrap();
    assert!(
        d.rect.w > 100.0 && d.rect.w <= album.preset.page.w * 0.6 + 1e-9,
        "{:?}",
        d.rect
    );

    // A film strip runs the free space, film-black and flat unless asked.
    let film = applied(
        &after,
        &run(&catalog, &after, &["ornament s1 film-35mm at=bottom"]),
    );
    let strip = ornaments_of(&film, 0).pop().unwrap();
    assert_eq!((strip.foil, strip.fill.as_deref()), (None, Some("#151417")));
    assert!(
        (strip.rect.h - 35.0).abs() < 1e-9 && strip.rect.w > 200.0,
        "{:?}",
        strip.rect
    );
    let silver = run(
        &catalog,
        &after,
        &["ornament s1 sprocket-edge at=bottom foil=silver"],
    );
    let sprocket = ornaments_of(&applied(&after, &silver), 0).pop().unwrap();
    assert_eq!(sprocket.foil, Some(Foil::Silver));

    // Clear takes them all off, in one step; a spread with none is fine.
    let cleared = applied(&film, &run(&catalog, &film, &["ornament s1 clear"]));
    assert!(ornaments_of(&cleared, 0).is_empty());
    assert!(
        run(&catalog, &cleared, &["ornament s1 clear"])
            .edits
            .is_empty()
    );
}

#[test]
fn an_ornament_needs_room() {
    let (catalog, ids) = catalog();
    // A spread covered from edge to edge has no free space.
    let mut album = filled(&catalog, &ids);
    let cover = album.preset.spread_with_bleed();
    let mut card = Shape::new(
        9_000,
        album_doc::Rect {
            x: -10.0,
            y: -10.0,
            w: cover.w + 20.0,
            h: cover.h + 20.0,
        },
        ShapeKind::Rectangle,
    );
    card.fill = Some("#FFFFFF".into());
    album.spreads[1].elements.push(Element::Shape(card));
    let (_, why) = failed(
        &catalog,
        &album,
        &["ornament s2 sun-mandala at=middle"],
        false,
    );
    assert!(why.contains("No room for the sun mandala"), "{why}");
    // A big size is capped to the room there.
    let blank = blank(1);
    let big = applied(
        &blank,
        &run(&catalog, &blank, &["ornament s1 leaf-wreath size=400"]),
    );
    let o = ornaments_of(&big, 0).pop().unwrap();
    assert!(
        o.rect.h < 305.0 && o.rect.w <= o.rect.h + 1e-9,
        "{:?}",
        o.rect
    );
}
