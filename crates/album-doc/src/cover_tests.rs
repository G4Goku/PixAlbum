use std::collections::HashSet;

use super::*;
use crate::edit::{Edit, apply};
use crate::model::{Background, TextBox};
use crate::preset::Binding;
use crate::testing::album;

/// A square 12 in lay-flat album (304.8 mm pages) of `n` spreads.
fn with_cover(n: u32) -> Album {
    let mut a = album(n);
    let spec = CoverSpec::for_binding(a.preset.binding);
    let elements = vec![text("Back", 40.0), text("Spine", 0.0), text("Front", 400.0)];
    apply(
        &mut a,
        &Edit::AddCover {
            spec,
            background: Background::default(),
            elements,
        },
    )
    .unwrap();
    // Put the spine text on the spine.
    let b = a.cover_box().unwrap();
    let cover = a.cover.as_mut().unwrap();
    cover.spread.elements[1].rect_mut().x = b.spine_x() + b.spine / 2.0 - 2.0;
    a
}

fn text(t: &str, x: f64) -> Element {
    let rect = Rect {
        x,
        y: 100.0,
        w: 4.0,
        h: 20.0,
    };
    Element::Text(TextBox::new(0, rect, t, "Lora", 12.0))
}

fn xs(a: &Album) -> Vec<f64> {
    let c = a.cover.as_ref().unwrap();
    c.spread.elements.iter().map(|e| e.rect().x).collect()
}

#[test]
fn papers_load_with_unique_ids_and_every_binding_has_one() {
    let ids: HashSet<&str> = papers().iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids.len(), papers().len());
    for b in [
        Binding::Layflat,
        Binding::FlushMount,
        Binding::PressBook,
        Binding::Sheet,
    ] {
        assert!(paper(default_paper(b)).is_some(), "{b:?}");
    }
}

#[test]
fn the_spine_is_sheets_times_paper_plus_boards_rounded_and_kept_in_range() {
    let spec = CoverSpec::for_binding(Binding::Layflat);
    assert_eq!(spec.estimate(10), 17.0); // 10 × 1.2 + 5
    assert_eq!(spec.estimate(11), 18.0); // 18.2 → 18
    assert_eq!(spec.estimate(0), 5.0);
    assert_eq!(spec.estimate(400), MAX_SPINE_MM);
    let thin = CoverSpec {
        boards_mm: 0.0,
        ..CoverSpec::for_binding(Binding::PressBook)
    };
    assert_eq!(thin.estimate(1), MIN_SPINE_MM);
    let typed = CoverSpec {
        spine_mm: Some(21.5),
        ..spec
    };
    assert_eq!(typed.spine(10), 21.5);
}

#[test]
fn bad_specs_are_refused() {
    let ok = CoverSpec::for_binding(Binding::Layflat);
    ok.check().unwrap();
    let bad = [
        CoverSpec {
            paper: "vellum".into(),
            ..ok.clone()
        },
        CoverSpec {
            spine_mm: Some(1.0),
            ..ok.clone()
        },
        CoverSpec {
            wrap_mm: 40.0,
            ..ok.clone()
        },
        CoverSpec {
            joint_mm: f64::NAN,
            ..ok.clone()
        },
    ];
    for spec in bad {
        assert!(spec.check().is_err(), "{spec:?}");
    }
    let err = CoverSpec {
        paper: "vellum".into(),
        ..ok
    }
    .check()
    .unwrap_err()
    .to_string();
    assert!(err.contains("layflat"), "{err}");
}

#[test]
fn the_view_is_one_spread_on_the_sheet_with_the_wrap_as_bleed() {
    let a = with_cover(10);
    let b = a.cover_box().unwrap();
    assert_eq!(b.board, 304.8 + 3.0);
    assert_eq!(b.h, 304.8 + 6.0);
    assert_eq!(b.spine, 17.0);
    assert!((b.w() - (2.0 * (307.8 + 8.0) + 17.0)).abs() < 1e-9);
    let v = a.cover_view().unwrap();
    assert_eq!(v.preset.id, COVER_PRESET);
    assert_eq!(v.preset.pages_per_spread, 1);
    assert_eq!(v.preset.bleed_mm, 18.0);
    assert_eq!(v.preset.page.w, b.w());
    assert_eq!(v.preset.dpi, a.preset.dpi);
    v.preset.check().unwrap();
    assert_eq!(v.spreads.len(), 1);
    assert_eq!(v.spreads[0].id, a.cover.as_ref().unwrap().spread.id);
    assert!(v.cover.is_none());
    assert!(album(3).cover_view().is_none());
}

#[test]
fn adding_spreads_moves_the_front_and_spine_and_undo_moves_them_back() {
    let mut a = with_cover(10);
    let before = xs(&a);
    let applied = apply(&mut a, &Edit::AddSpreads { at: 10, count: 5 })
        .unwrap()
        .unwrap();
    // 15 × 1.2 + 5 = 23: the spine is 6 mm wider.
    let after = xs(&a);
    assert_eq!(after[0], before[0], "the back stays");
    assert!(
        (after[1] - before[1] - 3.0).abs() < 1e-9,
        "the spine's middle moves half"
    );
    assert!(
        (after[2] - before[2] - 6.0).abs() < 1e-9,
        "the front moves all of it"
    );
    assert_eq!(a.cover.as_ref().unwrap().laid, a.cover_box().unwrap());
    for e in &applied.undo {
        apply(&mut a, e).unwrap();
    }
    for (x, y) in xs(&a).iter().zip(&before) {
        assert!((x - y).abs() < 1e-9);
    }
    a.check().unwrap();
}

#[test]
fn a_typed_spine_and_a_new_overhang_refit_and_undo() {
    let mut a = with_cover(10);
    let before = a.clone();
    let spec = CoverSpec {
        spine_mm: Some(30.0),
        overhang_mm: 5.0,
        ..a.cover.as_ref().unwrap().spec.clone()
    };
    let applied = apply(&mut a, &Edit::SetCoverSpec { spec })
        .unwrap()
        .unwrap();
    let c = a.cover.as_ref().unwrap();
    // Boards 2 mm wider, spine 13 mm wider: the front moves 15 mm, y moves 2 mm.
    assert!((c.spread.elements[2].rect().x - 415.0).abs() < 1e-9);
    assert!((c.spread.elements[0].rect().y - 102.0).abs() < 1e-9);
    // A typed spine no longer follows the spreads.
    apply(&mut a, &Edit::AddSpreads { at: 0, count: 3 }).unwrap();
    assert_eq!(a.cover_box().unwrap().spine, 30.0);
    let mut b = before.clone();
    apply(&mut b, &applied.redo[0]).unwrap();
    for e in &applied.undo {
        apply(&mut b, e).unwrap();
    }
    assert_eq!(xs(&b), xs(&before));
}

#[test]
fn adding_and_removing_a_cover_undo_and_redo_with_the_same_ids() {
    let start = album(4);
    let mut a = start.clone();
    let added = apply(
        &mut a,
        &Edit::AddCover {
            spec: CoverSpec::for_binding(Binding::Layflat),
            background: Background::default(),
            elements: vec![text("Front", 400.0)],
        },
    )
    .unwrap()
    .unwrap();
    assert_eq!(added.label, "Added a cover");
    a.check().unwrap();
    let with = a.clone();
    apply(&mut a, &added.undo[0]).unwrap();
    assert_eq!(a.cover, None);
    apply(&mut a, &added.redo[0]).unwrap();
    assert_eq!(a.cover, with.cover);
    assert!(
        apply(
            &mut a,
            &Edit::AddCover {
                spec: CoverSpec::for_binding(Binding::Layflat),
                background: Background::default(),
                elements: vec![],
            },
        )
        .is_err()
    );
    let removed = apply(&mut a, &Edit::RemoveCover).unwrap().unwrap();
    assert_eq!(removed.label, "Removed the cover");
    apply(&mut a, &removed.undo[0]).unwrap();
    assert_eq!(a.cover, with.cover);
}

#[test]
fn element_and_background_edits_reach_the_cover_but_layouts_and_moves_do_not() {
    let mut a = with_cover(3);
    let id = a.cover.as_ref().unwrap().spread.id;
    let added = apply(
        &mut a,
        &Edit::AddElements {
            spread: id,
            elements: vec![text("More", 500.0)],
        },
    )
    .unwrap()
    .unwrap();
    assert_eq!(a.cover.as_ref().unwrap().spread.elements.len(), 4);
    let bg = Background::Color {
        color: "#223344".into(),
    };
    let set = apply(
        &mut a,
        &Edit::SetBackground {
            spread: id,
            background: bg.clone(),
        },
    )
    .unwrap()
    .unwrap();
    assert_eq!(set.label, "Changed the background of the cover");
    assert_eq!(a.cover.as_ref().unwrap().spread.background, bg);
    let err = apply(
        &mut a,
        &Edit::SetLayout {
            spread: id,
            template: None,
            background: None,
            design: None,
            elements: vec![],
        },
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("not the cover"), "{err}");
    assert!(apply(&mut a, &Edit::RemoveSpreads { ids: vec![id] }).is_err());
    assert!(
        apply(
            &mut a,
            &Edit::MoveSpreads {
                ids: vec![id],
                to: 0
            }
        )
        .is_err()
    );
    // A spread may not take the cover's ids.
    let taken = added.redo.clone();
    assert!(apply(&mut a, &taken[0]).is_err());
    a.check().unwrap();
}

#[test]
fn a_cover_round_trips_and_an_album_without_one_writes_no_field() {
    let a = with_cover(3);
    let json = serde_json::to_string(&a).unwrap();
    let back: Album = serde_json::from_str(&json).unwrap();
    assert_eq!(back, a);
    let plain = serde_json::to_string(&album(3)).unwrap();
    assert!(!plain.contains("\"cover\""));
}
