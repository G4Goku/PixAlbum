use crate::edit::{Edit, apply};
use crate::element::{PhotoFrame, Rect, TextBox};
use crate::model::{Album, Background, DesignMark, Element, PageMark};
use crate::testing::{album, content};

fn rect(x: f64) -> Rect {
    Rect {
        x,
        y: 10.0,
        w: 50.0,
        h: 40.0,
    }
}

fn frame(id: u32, x: f64) -> Element {
    Element::Photo(PhotoFrame::new(id, rect(x)))
}

/// An album whose second spread holds two frames under a text box.
fn filled() -> (Album, u32) {
    let mut a = album(3);
    let spread = a.spreads[1].id;
    let text = Element::Text(TextBox::new(0, rect(5.0), "Anu & Rahul", "Lora", 18.0));
    let add = Edit::AddElements {
        spread,
        elements: vec![frame(0, 0.0), frame(0, 60.0), text],
    };
    apply(&mut a, &add).unwrap();
    (a, spread)
}

fn ids(a: &Album, spread: u32) -> Vec<u32> {
    let i = a.spread_index(spread).unwrap();
    a.spreads[i].elements.iter().map(Element::id).collect()
}

#[test]
fn a_layout_replaces_the_stack_in_one_undo_step() {
    let (start, spread) = filled();
    let before = ids(&start, spread);
    let text = start.spreads[1].elements[2].clone();
    let edit = Edit::SetLayout {
        spread,
        template: Some("s3-full-rows".into()),
        background: None,
        design: None,
        elements: vec![
            frame(0, 0.0),
            frame(0, 100.0),
            frame(0, 200.0),
            text.clone(),
        ],
    };
    let mut a = start.clone();
    let applied = apply(&mut a, &edit).unwrap().expect("a change");
    assert_eq!(applied.label, "Changed the layout");
    a.check().unwrap();
    let after = ids(&a, spread);
    assert_eq!(after.len(), 4);
    assert_eq!(after[3], text.id(), "the text keeps its id and place");
    assert!(
        after[..3].iter().all(|id| *id >= start.next_id),
        "new frames, new ids"
    );
    assert_eq!(a.spreads[1].template.as_deref(), Some("s3-full-rows"));
    let done = a.clone();

    for e in &applied.undo {
        apply(&mut a, e).unwrap();
    }
    assert_eq!(content(&a), content(&start));
    assert_eq!(ids(&a, spread), before);
    for e in &applied.redo {
        apply(&mut a, e).unwrap();
    }
    assert_eq!(content(&a), content(&done), "redo gives the same ids");
}

#[test]
fn ids_in_use_elsewhere_are_refused() {
    let (mut a, spread) = filled();
    let other = a.spreads[0].elements[0].id();
    let edit = Edit::SetLayout {
        spread,
        template: None,
        background: None,
        design: None,
        elements: vec![frame(other, 0.0)],
    };
    let err = apply(&mut a, &edit).unwrap_err().to_string();
    assert!(err.contains("already in use"), "{err}");
    let twice = Edit::SetLayout {
        spread,
        template: None,
        background: None,
        design: None,
        elements: vec![frame(900, 0.0), frame(900, 60.0)],
    };
    assert!(apply(&mut a, &twice).is_err());
    let next = a.next_id;
    let high = Edit::SetLayout {
        spread,
        template: None,
        background: None,
        design: None,
        elements: vec![frame(next + 10, 0.0)],
    };
    apply(&mut a, &high).unwrap();
    assert_eq!(a.next_id, next + 11, "ids never go backwards");
}

#[test]
fn nothing_to_change_and_bad_requests() {
    let (mut a, spread) = filled();
    let same = Edit::SetLayout {
        spread,
        template: None,
        background: None,
        design: None,
        elements: a.spreads[1].elements.clone(),
    };
    assert!(apply(&mut a, &same).unwrap().is_none());
    let missing = Edit::SetLayout {
        spread: 9999,
        template: None,
        background: None,
        design: None,
        elements: vec![],
    };
    assert!(
        apply(&mut a, &missing)
            .unwrap_err()
            .to_string()
            .contains("No spread")
    );
    let long = Edit::SetLayout {
        spread,
        template: Some("x".repeat(65)),
        background: None,
        design: None,
        elements: vec![],
    };
    assert!(apply(&mut a, &long).is_err());
    let mut bad = PhotoFrame::new(0, rect(0.0));
    bad.opacity = 2.0;
    let invalid = Edit::SetLayout {
        spread,
        template: None,
        background: None,
        design: None,
        elements: vec![Element::Photo(bad)],
    };
    assert!(apply(&mut a, &invalid).is_err());
}

#[test]
fn edits_round_trip_as_json() {
    let edit = Edit::SetLayout {
        spread: 3,
        template: Some("p1-full".into()),
        background: None,
        design: None,
        elements: vec![frame(7, 0.0)],
    };
    let json = serde_json::to_string(&edit).unwrap();
    assert!(
        json.starts_with(r#"{"op":"setLayout","spread":3,"template":"p1-full""#),
        "{json}"
    );
    assert_eq!(serde_json::from_str::<Edit>(&json).unwrap(), edit);
}

fn color(c: &str) -> Background {
    Background::Color { color: c.into() }
}

#[test]
fn a_design_changes_the_page_and_its_record_in_the_same_undo_step() {
    let (start, spread) = filled();
    let page = PageMark {
        before: start.spreads[1].background.clone(),
        set: color("#E8D9C4"),
    };
    let edit = Edit::SetLayout {
        spread,
        template: Some("a05-corner-drift".into()),
        elements: vec![frame(start.next_id, 0.0), frame(start.next_id + 1, 60.0)],
        background: Some(page.set.clone()),
        design: Some(Box::new(DesignMark {
            placed: vec![start.next_id + 1],
            page: Some(page),
            ..DesignMark::default()
        })),
    };
    let mut a = start.clone();
    let applied = apply(&mut a, &edit).unwrap().expect("a change");
    a.check().unwrap();
    assert_eq!(a.spreads[1].background, color("#E8D9C4"));
    assert_eq!(
        a.spreads[1].own_background(),
        &start.spreads[1].background,
        "the page before the design is remembered"
    );
    assert!(apply(&mut a, &edit).is_ok_and(|again| again.is_none()));
    for e in &applied.undo {
        apply(&mut a, e).unwrap();
    }
    assert_eq!(content(&a), content(&start));
    for e in &applied.redo {
        apply(&mut a, e).unwrap();
    }
    assert_eq!(a.spreads[1].design.as_ref().unwrap().placed.len(), 1);

    // A page the user chose after the design is the user's.
    a.spreads[1].background = color("#112233");
    assert_eq!(a.spreads[1].own_background(), &color("#112233"));

    // A copy's record names the copy's elements.
    apply(&mut a, &Edit::DuplicateSpreads { ids: vec![spread] }).unwrap();
    let copy = &a.spreads[2];
    assert_eq!(
        copy.design.as_ref().unwrap().placed,
        [copy.elements[1].id()]
    );
}

#[test]
fn history_from_before_designs_still_reads() {
    let json = r#"{"op":"setLayout","spread":2,"template":"s3-full-rows","elements":[]}"#;
    let edit: Edit = serde_json::from_str(json).unwrap();
    assert!(matches!(
        edit,
        Edit::SetLayout {
            background: None,
            design: None,
            ..
        }
    ));
    assert_eq!(
        serde_json::to_string(&edit).unwrap(),
        json,
        "and writes as before"
    );
    let text = TextBox::new(1, rect(5.0), "Anu", "Lora", 18.0);
    assert!(!serde_json::to_string(&text).unwrap().contains("sample"));
}
