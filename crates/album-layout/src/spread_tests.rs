use album_doc::{Crop, PhotoFrame, Shape, ShapeKind, TextBox, builtin_presets};

use super::*;
use crate::{Library, Parts, PhotoInfo, Tokens, rank, tokens_for};

fn preset() -> &'static Preset {
    builtin_presets()
        .iter()
        .find(|p| p.id == "square-12")
        .unwrap()
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

fn frame(id: u32, photo: Option<u32>, locked: bool) -> Element {
    let mut f = PhotoFrame::new(id, rect(20.0 * f64::from(id), 20.0, 100.0, 80.0));
    f.photo = photo.map(|id| PhotoRef {
        id,
        fp: format!("fp{id}"),
    });
    f.locked = locked;
    Element::Photo(f)
}

/// A colour block, a photo, a title, a locked photo and an empty frame, bottom first.
fn spread() -> Spread {
    let mut s = Spread::blank(1);
    s.background = Background::Color {
        color: "#FFFFFF".into(),
    };
    s.elements = vec![
        Element::Shape(Shape::new(
            2,
            rect(0.0, 0.0, 300.0, 300.0),
            ShapeKind::Rectangle,
        )),
        frame(3, Some(31), false),
        Element::Text(TextBox::new(
            4,
            rect(10.0, 250.0, 200.0, 30.0),
            "Anu & Rahul",
            "Lora",
            18.0,
        )),
        frame(5, Some(51), true),
        frame(6, None, false),
    ];
    s
}

fn plain<'a>(preset: &'a Preset, tokens: &'a Tokens) -> Setting<'a> {
    Setting {
        preset,
        tokens,
        look: None,
    }
}

fn photos(g: &Group) -> Vec<PhotoInfo> {
    g.photos
        .iter()
        .map(|_| PhotoInfo {
            width: 6000,
            height: 4000,
            ..PhotoInfo::default()
        })
        .collect()
}

#[test]
fn the_group_is_the_unlocked_frames() {
    let g = group(&spread());
    assert_eq!(g.at, [1, 4]);
    assert_eq!(
        g.photos
            .iter()
            .map(|p| p.as_ref().map(|p| p.id))
            .collect::<Vec<_>>(),
        [Some(31), None]
    );
}

#[test]
fn arranging_keeps_everything_else_in_its_place() {
    let s = spread();
    let g = group(&s);
    let fits = Library::builtin().fitting(preset(), "editorial");
    let t = tokens_for("editorial", preset());
    let ranked = rank(&fits, &photos(&g), preset(), &t, &[]);
    let best = &ranked[0];
    let out = arrange(&s, best, &g, &plain(preset(), &t), 100).elements;
    let ids: Vec<u32> = out.iter().map(Element::id).collect();
    assert_eq!(
        ids,
        [2, 100, 101, 4, 5],
        "new frames where the first old one was"
    );
    let new: Vec<&PhotoFrame> = out
        .iter()
        .filter_map(|e| match e {
            Element::Photo(f) if f.id >= 100 => Some(f),
            _ => None,
        })
        .collect();
    let placed: Vec<Option<u32>> = new.iter().map(|f| f.photo.as_ref().map(|p| p.id)).collect();
    assert!(
        placed.contains(&Some(31)) && placed.contains(&None),
        "{placed:?}"
    );
    for (k, f) in new.iter().enumerate() {
        assert_eq!(f.rect, best.slots[k].rect);
        if f.photo.is_none() {
            assert_eq!(
                f.crop,
                Crop::default(),
                "an empty frame keeps the plain crop"
            );
        }
        assert_eq!(f.border, t.border, "plain old frames take the style's look");
    }
}

#[test]
fn a_styled_frame_passes_its_look_on() {
    let mut s = spread();
    if let Element::Photo(f) = &mut s.elements[4] {
        f.radius_mm = 3.0;
    }
    let g = group(&s);
    let p = preset();
    let t = tokens_for("royal-heritage", p);
    let fits = Library::builtin().fitting(p, "royal-heritage");
    let best = &rank(&fits, &photos(&g), p, &t, &[])[0];
    for e in arrange(&s, best, &g, &plain(p, &t), 100).elements {
        if let Element::Photo(f) = e
            && f.id >= 100
        {
            assert_eq!((f.radius_mm, f.border.is_none()), (3.0, true));
        }
    }
}

#[test]
fn an_empty_spread_gets_empty_frames_at_the_bottom() {
    let mut s = spread();
    s.elements
        .retain(|e| !matches!(e, Element::Photo(f) if !f.locked));
    let g = group(&s);
    let p = preset();
    let t = tokens_for("editorial", p);
    let fits = Library::builtin().fitting(p, "editorial");
    let blanks = vec![
        PhotoInfo {
            width: 6000,
            height: 4000,
            ..PhotoInfo::default()
        };
        3
    ];
    let best = &rank(&fits, &blanks, p, &t, &[])[0];
    let out = arrange(&s, best, &g, &plain(p, &t), 100).elements;
    assert_eq!(out.len(), 3 + 3);
    assert!(
        out[..3]
            .iter()
            .all(|e| matches!(e, Element::Photo(f) if f.photo.is_none()))
    );
}

#[test]
fn a_spread_saves_as_a_layout_that_is_always_offered() {
    let p = preset();
    let mut s = Spread::blank(1);
    // A full-bleed left page and a smaller photo crossing onto the right one.
    let mut left = PhotoFrame::new(2, rect(-5.0, -5.0, 304.8 + 5.0, 314.8));
    left.photo = None;
    let cross = PhotoFrame::new(3, rect(280.0, 40.0, 150.0, 100.0));
    let gone = PhotoFrame::new(4, rect(700.0, 40.0, 50.0, 50.0));
    s.elements = vec![
        Element::Photo(left),
        Element::Photo(cross),
        Element::Photo(gone),
    ];
    let spec = saved_spec(&s, p, "saved-1").unwrap();
    let free = spec.free.clone().unwrap();
    assert_eq!(free.len(), 2, "a frame off the spread is left out");
    assert!(free[0].hero && !free[1].hero, "the largest is the hero");
    assert!((free[0].x + 5.0 / 609.6).abs() < 1e-9);
    assert!(spec.fold, "the second frame crosses the fold");
    assert_eq!(spec.scope, Scope::Spread);

    let lib = Library::builtin()
        .with(std::slice::from_ref(&spec))
        .unwrap();
    let saved = lib.get("saved-1").unwrap();
    assert!(matches!(saved.parts, Parts::Free(_)) && saved.photos == 2);
    let offered = lib.fitting(p, "fine-art");
    assert!(
        offered.iter().any(|f| f.layout.id == "saved-1"),
        "even where the style never bleeds"
    );
    assert!(
        Library::builtin()
            .with(&[LayoutSpec {
                id: "p1-full".into(),
                ..spec
            }])
            .is_err()
    );

    s.elements.clear();
    assert!(saved_spec(&s, p, "saved-2").is_none());
}
