use super::*;
use crate::model::MAX_SPREADS;
use crate::testing::{album, content};

fn ids(a: &Album) -> Vec<u32> {
    a.spreads.iter().map(|s| s.id).collect()
}

/// Applies `edit`, checks undo gives back `start` and redo gives the change again.
fn round_trip(start: &Album, edit: Edit) -> (Album, Applied) {
    let mut a = start.clone();
    let applied = apply(&mut a, &edit).unwrap().expect("a change");
    a.check().unwrap();
    let after = a.clone();
    for e in &applied.undo {
        apply(&mut a, e).unwrap();
    }
    assert_eq!(content(&a), content(start), "undo of {edit:?}");
    for e in &applied.redo {
        apply(&mut a, e).unwrap();
    }
    assert_eq!(content(&a), content(&after), "redo of {edit:?}");
    (after, applied)
}

#[test]
fn add_spreads_inserts_blanks_with_new_ids() {
    let start = album(3);
    let (a, applied) = round_trip(&start, Edit::AddSpreads { at: 1, count: 2 });
    assert_eq!(ids(&a), [1, 5, 6, 2, 3]);
    assert_eq!(applied.label, "Added 2 spreads");
    assert!(matches!(applied.redo[0], Edit::InsertSpreads { at: 1, .. }));
    let (a, _) = round_trip(&start, Edit::AddSpreads { at: 99, count: 1 });
    assert_eq!(ids(&a), [1, 2, 3, 5]);
}

#[test]
fn remove_spreads_puts_them_back_where_they_were() {
    let start = album(5);
    let (a, applied) = round_trip(&start, Edit::RemoveSpreads { ids: vec![4, 2] });
    assert_eq!(ids(&a), [1, 3, 5]);
    assert_eq!(applied.label, "Deleted 2 spreads");
    let (_, applied) = round_trip(&start, Edit::RemoveSpreads { ids: vec![3] });
    assert_eq!(applied.label, "Deleted spread 3");
}

#[test]
fn duplicate_copies_after_the_last_with_fresh_ids() {
    let start = album(3);
    let (a, applied) = round_trip(&start, Edit::DuplicateSpreads { ids: vec![1, 2] });
    assert_eq!(ids(&a), [1, 2, 5, 7, 3]);
    assert_eq!(applied.label, "Duplicated 2 spreads");
    let copy = &a.spreads[2];
    assert_eq!(copy.elements.len(), 1);
    assert_eq!(copy.elements[0].id(), 6, "the copied line has a new id");
    let (_, applied) = round_trip(&start, Edit::DuplicateSpreads { ids: vec![2] });
    assert_eq!(applied.label, "Duplicated spread 2");
}

#[test]
fn move_spreads_keeps_their_order() {
    let start = album(5);
    let (a, applied) = round_trip(
        &start,
        Edit::MoveSpreads {
            ids: vec![4],
            to: 1,
        },
    );
    assert_eq!(ids(&a), [1, 4, 2, 3, 5]);
    assert_eq!(applied.label, "Moved spread 4 to 2");
    let (a, applied) = round_trip(
        &start,
        Edit::MoveSpreads {
            ids: vec![2, 1],
            to: 9,
        },
    );
    assert_eq!(ids(&a), [3, 4, 5, 1, 2]);
    assert_eq!(applied.label, "Moved 2 spreads");
}

#[test]
fn reorder_rename_background_style_and_replace() {
    let start = album(3);
    let (a, _) = round_trip(
        &start,
        Edit::Reorder {
            order: vec![3, 1, 2],
        },
    );
    assert_eq!(ids(&a), [3, 1, 2]);
    let (a, applied) = round_trip(
        &start,
        Edit::Rename {
            name: "  Wedding ".into(),
        },
    );
    assert_eq!(
        (a.name.as_str(), applied.label.as_str()),
        ("Wedding", "Renamed the album")
    );
    let teal = Background::Color {
        color: "#0E6B6B".into(),
    };
    let (_, applied) = round_trip(
        &start,
        Edit::SetBackground {
            spread: 2,
            background: teal,
        },
    );
    assert_eq!(applied.label, "Changed the background of spread 2");
    let (_, applied) = round_trip(
        &start,
        Edit::SetStyle {
            style: "royal-heritage".into(),
        },
    );
    assert_eq!(applied.label, "Changed the style to Royal Heritage");
    let mut other = album(2);
    other.id = "elsewhere".into();
    let (a, _) = round_trip(
        &start,
        Edit::ReplaceAll {
            album: Box::new(other),
        },
    );
    assert_eq!(a.id, "a1", "the album keeps its own id");
    assert_eq!(ids(&a), [1, 2]);
    assert!(a.next_id >= start.next_id, "ids never go backwards");
}

#[test]
fn edits_that_change_nothing_are_not_steps() {
    let mut a = album(3);
    let white = Background::default();
    let same = [
        Edit::Rename {
            name: "Anu & Rahul".into(),
        },
        Edit::MoveSpreads {
            ids: vec![2],
            to: 1,
        },
        Edit::Reorder {
            order: vec![1, 2, 3],
        },
        Edit::SetBackground {
            spread: 1,
            background: white,
        },
        Edit::SetStyle {
            style: "minimal-classic".into(),
        },
        Edit::InsertSpreads {
            at: 0,
            spreads: vec![],
        },
        Edit::ReplaceAll {
            album: Box::new(a.clone()),
        },
    ];
    for edit in same {
        assert_eq!(apply(&mut a, &edit).unwrap(), None, "{edit:?}");
    }
}

#[test]
fn refused_edits_leave_the_album_alone() {
    let start = album(2);
    let bad = [
        Edit::RemoveSpreads { ids: vec![1, 2] },
        Edit::RemoveSpreads { ids: vec![9] },
        Edit::RemoveSpreads { ids: vec![] },
        Edit::AddSpreads { at: 0, count: 0 },
        Edit::AddSpreads { at: 0, count: 101 },
        Edit::DuplicateSpreads { ids: vec![7] },
        Edit::Reorder { order: vec![1] },
        Edit::Reorder { order: vec![1, 1] },
        Edit::Rename { name: " ".into() },
        Edit::SetBackground {
            spread: 1,
            background: Background::Color {
                color: "teal".into(),
            },
        },
        Edit::SetBackground {
            spread: 9,
            background: Background::default(),
        },
        Edit::SetStyle {
            style: "neon".into(),
        },
        Edit::InsertSpreads {
            at: 0,
            spreads: vec![Spread::blank(1)],
        },
        Edit::InsertSpreads {
            at: 0,
            spreads: vec![Spread::blank(0)],
        },
    ];
    for edit in bad {
        let mut a = start.clone();
        assert!(apply(&mut a, &edit).is_err(), "{edit:?} is refused");
        assert_eq!(a, start, "{edit:?} changed nothing");
    }
}

#[test]
fn spread_count_has_a_ceiling() {
    let mut a = album(MAX_SPREADS as u32 - 1);
    let next = a.next_id;
    assert!(apply(&mut a, &Edit::AddSpreads { at: 0, count: 2 }).is_err());
    assert!(apply(&mut a, &Edit::DuplicateSpreads { ids: vec![1, 2] }).is_err());
    assert_eq!(a.next_id, next, "no ids handed out");
}

#[test]
fn inserting_known_ids_moves_the_counter_past_them() {
    let mut a = album(1);
    apply(
        &mut a,
        &Edit::InsertSpreads {
            at: 1,
            spreads: vec![Spread::blank(40)],
        },
    )
    .unwrap();
    assert_eq!(a.next_id, 41);
}
