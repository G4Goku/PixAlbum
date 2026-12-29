use album_doc::{Binding, Element, PhotoFrame, Rect, apply as apply_edit};

use super::*;
use crate::layouts::layout_shape;
use crate::layouts::tests::{album, catalog};

/// All the designs there are.
fn total() -> usize {
    Library::album_designs().layouts().len()
}

fn photo_ids(elements: &[Element]) -> Vec<u32> {
    let mut ids: Vec<u32> = elements
        .iter()
        .filter_map(|e| match e {
            Element::Photo(f) => f.photo.as_ref().map(|p| p.id),
            _ => None,
        })
        .collect();
    ids.sort_unstable();
    ids
}

#[test]
fn an_empty_spread_is_offered_every_design() {
    let (catalog, _) = catalog();
    let start = album(&[]);
    let spread = start.spreads[0].id;
    let all = album_designs(&catalog, &start, spread, None).unwrap();
    assert_eq!(all.len(), total());
    assert!(
        all.windows(2)
            .all(|w| w[0].frames.len() <= w[1].frames.len())
    );
    let last = all.last().unwrap();
    let edit = apply(&catalog, &start, spread, &last.id, None).unwrap();
    let mut a = start.clone();
    apply_edit(&mut a, &edit).unwrap();
    a.check().unwrap();
    let now = &a.spreads[0];
    assert_eq!(now.elements.len(), last.frames.len());
    assert!(photo_ids(&now.elements).is_empty());
    assert_eq!(now.template.as_deref(), Some(last.id.as_str()));
}

#[test]
fn an_empty_spread_shows_designs_from_an_album_of_its_shape_first() {
    let (catalog, _) = catalog();
    let mut a = album(&[]);
    let first = |a: &Album, count: usize| {
        let all = album_designs(&catalog, a, a.spreads[0].id, None).unwrap();
        let found = all.iter().find(|d| d.frames.len() == count).unwrap();
        found.id.chars().next().unwrap()
    };
    let h = a.preset.page.h;
    a.preset.page.w = h * 0.75;
    assert_eq!(first(&a, 4), 'a', "3:2, as 24 x 16 in");
    a.preset.page.w = h * 1.25;
    assert_eq!(first(&a, 4), 'b', "5:2, as 30 x 12 in");
    for d in Library::album_designs().layouts() {
        assert!(stretch(&d.id, &a.preset) < 2.0, "{} has a shape", d.id);
    }
}

#[test]
fn a_design_holds_every_photo_once_and_leaves_spare_frames_empty() {
    let (catalog, ids) = catalog();
    let start = album(&ids);
    let spread = start.spreads[1].id;
    let all = album_designs(&catalog, &start, spread, None).unwrap();
    assert!(all.len() < total(), "designs for two photos are left out");
    assert_eq!(all[0].frames.len(), 3, "the closest count first");
    for d in &all {
        let mut placed: Vec<u32> = d.frames.iter().filter_map(|f| f.photo).collect();
        placed.sort_unstable();
        assert_eq!(placed, ids, "{}", d.id);
        let edit = apply(&catalog, &start, spread, &d.id, None).unwrap();
        let mut a = start.clone();
        let applied = apply_edit(&mut a, &edit).unwrap().expect("a change");
        a.check().unwrap();
        let now = &a.spreads[1].elements;
        assert_eq!(photo_ids(now), ids, "{}", d.id);
        assert_eq!(now.len(), d.frames.len() + 1, "{}", d.id);
        assert!(matches!(now.last(), Some(Element::Text(_))), "the title");
        for e in &applied.undo {
            apply_edit(&mut a, e).unwrap();
        }
        assert_eq!(a.spreads, start.spreads, "one step undoes {}", d.id);
    }
}

#[test]
fn trying_designs_in_turn_does_not_count_the_empty_frames() {
    let (catalog, ids) = catalog();
    let mut a = album(&ids);
    let spread = a.spreads[1].id;
    let before = album_designs(&catalog, &a, spread, None).unwrap();
    // 18 frames for three photos, then back to a small design.
    let edit = apply(&catalog, &a, spread, "a14-staircase", None).unwrap();
    apply_edit(&mut a, &edit).unwrap();
    let again = album_designs(&catalog, &a, spread, None).unwrap();
    assert_eq!(again, before, "each card still shows what a click does");
    assert_eq!(again[0].frames.len(), 3);
    let edit = apply(&catalog, &a, spread, &again[0].id, None).unwrap();
    apply_edit(&mut a, &edit).unwrap();
    assert_eq!(photo_ids(&a.spreads[1].elements), ids);
    assert_eq!(a.spreads[1].elements.len(), 4);
}

#[test]
fn a_design_too_small_or_unknown_is_refused_and_locked_frames_stay() {
    let (catalog, ids) = catalog();
    let mut a = album(&ids);
    let spread = a.spreads[1].id;
    let err = apply(&catalog, &a, spread, "a52-breath", None).unwrap_err();
    assert!(err.to_string().contains("does not fit"), "{err}");
    assert!(apply(&catalog, &a, spread, "a99-nothing", None).is_err());

    let mut locked = PhotoFrame::new(
        0,
        Rect {
            x: 10.0,
            y: 10.0,
            w: 50.0,
            h: 50.0,
        },
    );
    locked.locked = true;
    let elements = vec![Element::Photo(locked)];
    apply_edit(&mut a, &Edit::AddElements { spread, elements }).unwrap();
    let edit = apply(&catalog, &a, spread, "a03-hang-under", None).unwrap();
    apply_edit(&mut a, &edit).unwrap();
    let kept = a.spreads[1]
        .elements
        .iter()
        .filter(|e| matches!(e, Element::Photo(f) if f.locked && f.rect.w == 50.0))
        .count();
    assert_eq!(kept, 1);
}

#[test]
fn press_books_get_no_design_across_the_fold() {
    let (catalog, _) = catalog();
    let mut a = album(&[]);
    a.preset.binding = Binding::PressBook;
    let all = album_designs(&catalog, &a, a.spreads[0].id, None).unwrap();
    assert!(!all.is_empty() && all.len() < total());
    assert!(
        all.iter()
            .all(|d| !Library::album_designs().get(&d.id).unwrap().fold)
    );
}

#[test]
fn a_design_has_a_shape_for_claude() {
    assert_eq!(
        layout_shape("a52-breath", &[]).as_deref(),
        Some("free-form, 2 frames")
    );
}

#[test]
fn designs_come_in_their_look_and_one_step_undoes_it() {
    let (catalog, ids) = catalog();
    let start = album(&ids);
    let spread = start.spreads[1].id;
    let colors = SpreadColors::new("no-previews".into());
    let all = album_designs(&catalog, &start, spread, Some(&colors)).unwrap();
    let plain = album_designs(&catalog, &start, spread, None).unwrap();
    assert_eq!(all.len(), plain.len());
    for (d, p) in all.iter().zip(&plain) {
        assert_eq!(d.id, p.id, "the look does not change the order");
        let edit = apply(&catalog, &start, spread, &d.id, Some(&colors)).unwrap();
        let mut a = start.clone();
        let applied = apply_edit(&mut a, &edit).unwrap().expect("a change");
        a.check().unwrap();
        let now = &a.spreads[1];
        assert_eq!(photo_ids(&now.elements), ids, "{}", d.id);
        // The user's title may stand where a sample would.
        let own = d.frames.len() + 1;
        assert!(now.elements.len() >= own && now.elements.len() <= own + d.decor.len());
        // Another click, places only: nothing of the look is left.
        let edit = apply(&catalog, &a, spread, &d.id, None).unwrap();
        let mut b = a.clone();
        apply_edit(&mut b, &edit).unwrap();
        assert_eq!(b.spreads[1].elements.len(), own, "{}", d.id);
        assert_eq!(b.spreads[1].background, start.spreads[1].background);
        assert_eq!(b.spreads[1].design, None);
        for e in &applied.undo {
            apply_edit(&mut a, e).unwrap();
        }
        assert_eq!(a.spreads, start.spreads, "one step undoes {}", d.id);
    }
}
