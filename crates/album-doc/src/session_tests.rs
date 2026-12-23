use super::*;
use crate::catalog::styles;
use crate::edit::Edit;
use crate::history::HISTORY_LIMIT;
use crate::model::{Background, Element, PhotoFrame, Rect, Shape, ShapeKind};
use crate::testing::{Rng, album, content};

/// A random edit for the album as it is now; one in ten is refused on purpose.
fn random_edit(a: &Album, r: &mut Rng) -> Edit {
    let ids: Vec<u32> = a.spreads.iter().map(|s| s.id).collect();
    let n = ids.len();
    let some = |r: &mut Rng, most: usize| -> Vec<u32> {
        let k = 1 + r.below(most.min(n));
        (0..k).map(|_| ids[r.below(n)]).collect()
    };
    let spread = &a.spreads[r.below(n)];
    let els: Vec<u32> = spread.elements.iter().map(Element::id).collect();
    match r.below(14) {
        0 => Edit::AddSpreads {
            at: r.below(n + 2) as u32,
            count: 1 + r.below(3) as u32,
        },
        1 if n > 2 => Edit::RemoveSpreads { ids: some(r, 2) },
        2 => Edit::DuplicateSpreads { ids: some(r, 2) },
        3 => Edit::MoveSpreads {
            ids: some(r, 3),
            to: r.below(n + 1) as u32,
        },
        4 => {
            let mut order = ids.clone();
            for i in (1..order.len()).rev() {
                order.swap(i, r.below(i + 1));
            }
            Edit::Reorder { order }
        }
        5 => Edit::Rename {
            name: format!("Album {}", r.below(4)),
        },
        6 => Edit::SetBackground {
            spread: ids[r.below(n)],
            background: Background::Color {
                color: ["#FFFFFF", "#151417", "#F7F1EB"][r.below(3)].into(),
            },
        },
        7 => Edit::SetStyle {
            style: styles()[r.below(styles().len())].id.clone(),
        },
        8 => Edit::RemoveSpreads { ids: vec![9_999] },
        10 => {
            let rect = Rect {
                x: r.below(300) as f64,
                y: r.below(200) as f64,
                w: 10.0 + r.below(100) as f64,
                h: 10.0 + r.below(100) as f64,
            };
            let element = if r.below(2) == 0 {
                Element::Photo(PhotoFrame::new(0, rect))
            } else {
                Element::Shape(Shape::new(0, rect, ShapeKind::Ellipse))
            };
            Edit::AddElements {
                spread: spread.id,
                elements: vec![element; 1 + r.below(2)],
            }
        }
        11 if !els.is_empty() => Edit::RemoveElements {
            spread: spread.id,
            ids: vec![els[r.below(els.len())]],
        },
        12 if !els.is_empty() => {
            let mut e = spread.elements[r.below(els.len())].clone();
            match &mut e {
                Element::Photo(f) => f.rect.x += 1.0 + r.below(5) as f64,
                Element::Text(t) => t.opacity = 0.5,
                Element::Shape(s) => s.hidden = !s.hidden,
            }
            Edit::UpdateElements {
                spread: spread.id,
                elements: vec![e],
            }
        }
        13 if els.len() > 1 => {
            let mut order = els.clone();
            for i in (1..order.len()).rev() {
                order.swap(i, r.below(i + 1));
            }
            Edit::ArrangeElements {
                spread: spread.id,
                order,
            }
        }
        _ => {
            let mut other = a.clone();
            other.spreads.reverse();
            other.name = "Restored".into();
            Edit::ReplaceAll {
                album: Box::new(other),
            }
        }
    }
}

#[test]
fn random_edit_sequences_undo_and_redo_exactly() {
    let mut total = 0;
    for seed in 0..500 {
        let mut r = Rng::new(seed);
        let start = album(4);
        let mut session = AlbumSession::new(start.clone(), History::default());
        let mut steps = 0;
        for _ in 0..30 {
            let edit = random_edit(session.album(), &mut r);
            let before = session.album().clone();
            match session.edit(std::slice::from_ref(&edit), None, 1.0) {
                Ok(Some(_)) => steps += 1,
                Ok(None) => {}
                Err(_) => assert_eq!(session.album(), &before, "seed {seed}: refused {edit:?}"),
            }
            session.album().check().unwrap();
        }
        let end = session.album().clone();
        for _ in 0..steps {
            assert!(session.undo(2.0).unwrap().is_some(), "seed {seed}");
        }
        assert_eq!(session.undo(2.0).unwrap(), None);
        assert_eq!(
            content(session.album()),
            content(&start),
            "seed {seed}: undo all"
        );
        for _ in 0..steps {
            assert!(session.redo(3.0).unwrap().is_some(), "seed {seed}");
        }
        assert_eq!(
            content(session.album()),
            content(&end),
            "seed {seed}: redo all"
        );
        session.album().check().unwrap();
        total += steps;
    }
    println!("{total} steps recorded");
    assert!(
        total > 500 * 20,
        "most random edits change something ({total} steps)"
    );
}

#[test]
fn keeps_the_last_hundred_steps() {
    let mut session = AlbumSession::new(album(2), History::default());
    for i in 0..=HISTORY_LIMIT {
        let rename = Edit::Rename {
            name: format!("n{i}"),
        };
        session.edit(&[rename], None, 1.0).unwrap();
    }
    assert_eq!(session.history().undo_len(), HISTORY_LIMIT);
    for _ in 0..HISTORY_LIMIT {
        session.undo(2.0).unwrap().unwrap();
    }
    assert_eq!(session.album().name, "n0", "the oldest step fell off");
    assert_eq!(session.undo(2.0).unwrap(), None);
    assert_eq!(session.history().redo_len(), HISTORY_LIMIT);
}

#[test]
fn labels_revision_and_saved_state() {
    let mut session = AlbumSession::new(album(3), History::default());
    assert_eq!((session.undo_label(), session.redo_label()), (None, None));
    assert!(!session.is_dirty());
    let added = session
        .edit(&[Edit::AddSpreads { at: 3, count: 1 }], None, 5.0)
        .unwrap();
    assert_eq!(added.as_deref(), Some("Added 1 spread"));
    assert_eq!(session.album().revision, 1);
    assert_eq!(session.album().modified_ms, 5.0);
    assert!(session.is_dirty());
    session.mark_saved(0);
    assert!(session.is_dirty(), "revision 0 is not the current one");
    session.mark_saved(1);
    assert!(!session.is_dirty());

    assert_eq!(
        session.undo(6.0).unwrap().as_deref(),
        Some("Added 1 spread")
    );
    assert_eq!(session.redo_label(), Some("Added 1 spread"));
    assert_eq!(session.album().revision, 2);
    assert!(session.is_dirty());

    let moved = Edit::MoveSpreads {
        ids: vec![3],
        to: 0,
    };
    session.edit(&[moved], None, 7.0).unwrap();
    assert_eq!(session.undo_label(), Some("Moved spread 3 to 1"));
    assert_eq!(session.redo_label(), None, "a new change clears redo");
}

#[test]
fn several_edits_are_one_step_or_nothing() {
    let mut session = AlbumSession::new(album(3), History::default());
    let start = session.album().clone();
    let both = [
        Edit::Rename {
            name: "Reception".into(),
        },
        Edit::RemoveSpreads { ids: vec![2] },
    ];
    let label = session.edit(&both, None, 1.0).unwrap();
    assert_eq!(label.as_deref(), Some("Renamed the album and 1 more"));
    assert_eq!(session.history().undo_len(), 1);
    session.undo(2.0).unwrap();
    assert_eq!(content(session.album()), content(&start));

    let half_bad = [
        Edit::Rename {
            name: "Haldi".into(),
        },
        Edit::RemoveSpreads { ids: vec![42] },
    ];
    let before = session.album().clone();
    assert!(session.edit(&half_bad, None, 3.0).is_err());
    assert_eq!(session.album(), &before, "the rename was rolled back");

    let custom = session.edit(&both, Some("Tidied up".into()), 4.0).unwrap();
    assert_eq!(custom.as_deref(), Some("Tidied up"));
}

#[test]
fn a_history_that_no_longer_fits_is_dropped() {
    let mut a = album(2);
    let mut history = History::default();
    history.record(crate::history::Step {
        label: "Deleted spread 9".into(),
        redo: vec![],
        undo: vec![Edit::RemoveSpreads { ids: vec![9] }],
    });
    a.revision = 4;
    let mut session = AlbumSession::new(a.clone(), history);
    assert!(session.undo(1.0).is_err());
    assert_eq!(session.album(), &a);
    assert_eq!(session.undo_label(), None);
}
