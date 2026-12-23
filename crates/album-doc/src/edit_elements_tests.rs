use crate::edit::{Applied, Edit, apply};
use crate::element::{PhotoFrame, Rect, Shadow, Shape, ShapeKind, TextBox};
use crate::model::{Album, Background, Element, Texture};
use crate::testing::{album, content};

use super::MAX_ELEMENTS;

fn rect(x: f64) -> Rect {
    Rect {
        x,
        y: 10.0,
        w: 50.0,
        h: 40.0,
    }
}

fn frame(x: f64) -> Element {
    Element::Photo(PhotoFrame::new(0, rect(x)))
}

fn text() -> Element {
    Element::Text(TextBox::new(0, rect(5.0), "Anu & Rahul", "Lora", 18.0))
}

fn stack(a: &Album, spread: usize) -> Vec<u32> {
    a.spreads[spread].elements.iter().map(Element::id).collect()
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

/// An album whose second spread holds three frames and a text box.
fn filled() -> Album {
    let mut a = album(3);
    let spread = a.spreads[1].id;
    let add = Edit::AddElements {
        spread,
        elements: vec![frame(0.0), frame(60.0), frame(120.0), text()],
    };
    apply(&mut a, &add).unwrap();
    a
}

#[test]
fn add_puts_elements_on_top_with_new_ids() {
    let start = album(2);
    let spread = start.spreads[0].id;
    let (after, applied) = round_trip(
        &start,
        Edit::AddElements {
            spread,
            elements: vec![frame(0.0)],
        },
    );
    assert_eq!(applied.label, "Added a photo frame");
    let ids = stack(&after, 0);
    assert_eq!(ids.len(), 2, "on top of the line already there");
    assert_eq!(ids[1], start.next_id);
    assert_eq!(after.next_id, start.next_id + 1);
    // The redo is an insert with that id, so redo after undo gives the same ids.
    assert!(matches!(
        &applied.redo[0],
        Edit::InsertElements { at: 1, .. }
    ));

    let (_, two) = round_trip(
        &start,
        Edit::AddElements {
            spread,
            elements: vec![frame(0.0), text()],
        },
    );
    assert_eq!(two.label, "Added 2 elements");
}

#[test]
fn remove_puts_elements_back_where_they_were() {
    let start = filled();
    let ids = stack(&start, 1);
    let spread = start.spreads[1].id;
    let (after, applied) = round_trip(
        &start,
        Edit::RemoveElements {
            spread,
            ids: vec![ids[3], ids[0]],
        },
    );
    assert_eq!(stack(&after, 1), vec![ids[1], ids[2]]);
    assert_eq!(applied.label, "Deleted 2 elements");
    let (_, one) = round_trip(
        &start,
        Edit::RemoveElements {
            spread,
            ids: vec![ids[3]],
        },
    );
    assert_eq!(one.label, "Deleted the text box");
}

#[test]
fn update_replaces_by_id_and_keeps_the_stack() {
    let start = filled();
    let spread = start.spreads[1].id;
    let mut moved = start.spreads[1].elements[1].clone();
    let Element::Photo(f) = &mut moved else {
        panic!("a frame")
    };
    f.rect.x = 75.0;
    f.shadow = Some(Shadow {
        dx_mm: 1.0,
        dy_mm: 1.0,
        blur_mm: 2.0,
        color: "#000000".into(),
        opacity: 0.4,
    });
    let same = start.spreads[1].elements[2].clone();
    let (after, applied) = round_trip(
        &start,
        Edit::UpdateElements {
            spread,
            elements: vec![moved.clone(), same],
        },
    );
    assert_eq!(after.spreads[1].elements[1], moved);
    assert_eq!(stack(&after, 1), stack(&start, 1));
    assert_eq!(
        applied.label, "Changed the photo frame",
        "unchanged ones don't count"
    );
    let Edit::UpdateElements { elements, .. } = &applied.redo[0] else {
        panic!("an update")
    };
    assert_eq!(elements.len(), 1);
}

#[test]
fn arrange_changes_the_stacking_order() {
    let start = filled();
    let spread = start.spreads[1].id;
    let mut order = stack(&start, 1);
    order.rotate_left(1);
    let (after, applied) = round_trip(
        &start,
        Edit::ArrangeElements {
            spread,
            order: order.clone(),
        },
    );
    assert_eq!(stack(&after, 1), order);
    assert_eq!(applied.label, "Changed the stacking order");
}

#[test]
fn backgrounds_of_every_kind_round_trip() {
    let start = album(2);
    let spread = start.spreads[0].id;
    let kinds = [
        Background::Gradient {
            from: "#F7F1EB".into(),
            to: "#C9A24A".into(),
            angle: 135.0,
        },
        Background::Texture {
            texture: Texture::Paper,
            color: "#FAF6EF".into(),
            ink: "#E2D6C2".into(),
            scale: 1.5,
        },
    ];
    for background in kinds {
        round_trip(&start, Edit::SetBackground { spread, background });
    }
}

#[test]
fn edits_that_change_nothing_are_not_steps() {
    let mut a = filled();
    let spread = a.spreads[1].id;
    let same = a.spreads[1].elements.clone();
    let order = stack(&a, 1);
    let cases = [
        Edit::AddElements {
            spread,
            elements: vec![],
        },
        Edit::UpdateElements {
            spread,
            elements: same,
        },
        Edit::ArrangeElements { spread, order },
    ];
    for edit in cases {
        assert_eq!(apply(&mut a, &edit).unwrap(), None, "{edit:?}");
    }
}

#[test]
fn refused_edits_leave_the_album_alone() {
    let start = filled();
    let spread = start.spreads[1].id;
    let ids = stack(&start, 1);
    let bad_colour = {
        let mut e = start.spreads[1].elements[3].clone();
        let Element::Text(t) = &mut e else {
            panic!("text")
        };
        t.color = "red".into();
        e
    };
    let nan = Element::Photo(PhotoFrame::new(
        0,
        Rect {
            x: f64::NAN,
            y: 0.0,
            w: 1.0,
            h: 1.0,
        },
    ));
    let mut faint = Shape::new(0, rect(0.0), ShapeKind::Rectangle);
    faint.opacity = 1.5;
    let cases = [
        Edit::AddElements {
            spread: 9_999,
            elements: vec![frame(0.0)],
        },
        Edit::AddElements {
            spread,
            elements: vec![nan],
        },
        Edit::AddElements {
            spread,
            elements: vec![Element::Shape(faint)],
        },
        Edit::UpdateElements {
            spread,
            elements: vec![bad_colour],
        },
        Edit::RemoveElements {
            spread,
            ids: vec![ids[0], 9_999],
        },
        Edit::InsertElements {
            spread,
            at: 0,
            elements: vec![start.spreads[1].elements[0].clone()],
        },
        Edit::ArrangeElements {
            spread,
            order: ids[1..].to_vec(),
        },
        Edit::SetBackground {
            spread,
            background: Background::Gradient {
                from: "#FFFFFF".into(),
                to: "#00000".into(),
                angle: 0.0,
            },
        },
    ];
    for edit in cases {
        let mut a = start.clone();
        assert!(apply(&mut a, &edit).is_err(), "{edit:?} is refused");
        assert_eq!(a, start, "{edit:?} changed nothing");
    }
}

#[test]
fn a_spread_has_an_element_ceiling() {
    let mut a = album(1);
    let spread = a.spreads[0].id;
    let room = MAX_ELEMENTS - a.spreads[0].elements.len();
    let fill = Edit::AddElements {
        spread,
        elements: vec![frame(0.0); room],
    };
    apply(&mut a, &fill).unwrap();
    let more = Edit::AddElements {
        spread,
        elements: vec![frame(0.0)],
    };
    assert!(apply(&mut a, &more).is_err());
}

#[test]
fn duplicated_spreads_renew_element_ids_and_keep_groups() {
    let mut a = filled();
    let spread = a.spreads[1].id;
    let mut grouped = a.spreads[1].elements[0].clone();
    if let Element::Photo(f) = &mut grouped {
        f.group = Some(f.id);
    }
    apply(
        &mut a,
        &Edit::UpdateElements {
            spread,
            elements: vec![grouped],
        },
    )
    .unwrap();
    apply(&mut a, &Edit::DuplicateSpreads { ids: vec![spread] }).unwrap();
    a.check().unwrap();
    let copy = &a.spreads[2].elements[0];
    let Element::Photo(f) = copy else {
        panic!("a frame")
    };
    assert_ne!(f.id, stack(&a, 1)[0]);
    assert_eq!(f.group, Some(stack(&a, 1)[0]), "the group label is kept");
}
