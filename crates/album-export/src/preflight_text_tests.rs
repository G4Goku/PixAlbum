//! Issue texts, the JSON the app reads, and keeping the issues of the spreads exported.

use super::*;

#[test]
fn messages_say_where_and_what() {
    let low = Issue {
        level: Level::Error,
        spread: Some(2),
        cover: false,
        element: Some(12),
        photo: Some(3),
        problem: Problem::LowResolution {
            ppi: 127.4,
            dpi: 300,
        },
    };
    assert_eq!(
        low.message(),
        "Spread 3: photo 3 prints at 127 PPI, below the 300 DPI asked for"
    );
    let bg = Issue {
        level: Level::Error,
        spread: Some(0),
        cover: false,
        element: None,
        photo: Some(4),
        problem: Problem::Missing,
    };
    assert_eq!(
        bg.message(),
        "Spread 1, background: photo 4 is missing; relink it in the Library"
    );
    let rep = Issue {
        level: Level::Warning,
        spread: Some(1),
        cover: false,
        element: Some(20),
        photo: Some(1),
        problem: Problem::Repeated { uses: 3, first: 0 },
    };
    assert_eq!(
        rep.message(),
        "Spread 2: photo 1 is used 3 times (first on spread 1)"
    );
    let count = Issue {
        level: Level::Warning,
        spread: None,
        cover: false,
        element: None,
        photo: None,
        problem: Problem::SpreadCount {
            count: 2,
            min: Some(3),
            max: None,
        },
    };
    assert_eq!(
        count.message(),
        "The album has 2 spreads; the print takes at least 3"
    );
}

#[test]
fn issues_serialise_for_the_app() {
    let low = Issue {
        level: Level::Warning,
        spread: Some(0),
        cover: false,
        element: Some(11),
        photo: Some(2),
        problem: Problem::LowResolution {
            ppi: 190.5,
            dpi: 300,
        },
    };
    assert_eq!(
        serde_json::to_value(&low).unwrap(),
        serde_json::json!({"level": "warning", "spread": 0, "cover": false, "element": 11, "photo": 2, "problem": {"kind": "lowResolution", "ppi": 190.5, "dpi": 300}})
    );
    let empty = Issue {
        level: Level::Warning,
        spread: Some(0),
        cover: false,
        element: Some(10),
        photo: None,
        problem: Problem::EmptyFrame,
    };
    assert_eq!(
        serde_json::to_value(&empty).unwrap()["problem"],
        serde_json::json!({"kind": "emptyFrame"})
    );
    let tone = Problem::Tone {
        shift: ToneShift::Cooler,
        by: 18.5,
    };
    assert_eq!(
        serde_json::to_value(&tone).unwrap(),
        serde_json::json!({"kind": "tone", "shift": "cooler", "by": 18.5})
    );
}

#[test]
fn a_photo_out_of_tone_says_which_way() {
    let issue = Issue {
        level: Level::Warning,
        spread: Some(3),
        cover: false,
        element: Some(5),
        photo: Some(14),
        problem: Problem::Tone {
            shift: ToneShift::Darker,
            by: 30.0,
        },
    };
    assert_eq!(
        issue.message(),
        "Spread 4: photo 14 is much darker than the other photos on the spread"
    );
    assert_eq!(issue.problem.brief(), "darker than the spread");
}

#[test]
fn briefs_are_a_few_words() {
    let brief = |p: Problem| p.brief();
    assert_eq!(brief(Problem::Missing), "missing");
    assert_eq!(
        brief(Problem::LowResolution {
            ppi: 151.6,
            dpi: 300
        }),
        "152 ppi < 300 dpi"
    );
    assert_eq!(brief(Problem::EmptyFrame), "empty frame");
    assert_eq!(brief(Problem::OutsideSafeArea), "text past safe area");
    assert_eq!(brief(Problem::InGutter), "text in gutter");
    assert_eq!(
        brief(Problem::Repeated { uses: 3, first: 1 }),
        "used 3 times, first s02"
    );
    let count = |min, max| {
        brief(Problem::SpreadCount {
            count: 40,
            min,
            max,
        })
    };
    assert_eq!(count(Some(10), Some(30)), "40 spreads, print takes 10-30");
    assert_eq!(count(Some(50), None), "40 spreads, print takes at least 50");
    assert_eq!(count(None, Some(30)), "40 spreads, print takes at most 30");
}

#[test]
fn only_the_spreads_exported_are_checked() {
    let mut a = album(vec![
        spread(1, vec![frame(10, 4)]),
        spread(2, vec![frame(20, 1)]),
        spread(3, vec![frame(30, 3)]),
    ]);
    a.preset.min_spreads = Some(5);
    let all = preflight(
        &a,
        300,
        &facts(),
        &album_doc::Looks::builtin(),
        &album_doc::CustomFonts::bundled(),
    );
    assert_eq!(all.len(), 3);
    let wheres = |spreads: &[u32]| -> Vec<Option<u32>> {
        selected(all.clone(), &a, spreads)
            .iter()
            .map(|i| i.spread)
            .collect()
    };
    assert_eq!(wheres(&[]), vec![None, Some(0), Some(2)]);
    assert_eq!(wheres(&[2, 3]), vec![None, Some(2)]);
    assert_eq!(wheres(&[2]), vec![None]);
}

#[test]
fn cover_issues_say_cover() {
    let issue = Issue {
        level: Level::Warning,
        spread: None,
        cover: true,
        element: Some(4),
        photo: None,
        problem: Problem::SpineText,
    };
    assert_eq!(
        issue.message(),
        "Cover: text on the spine runs over its edges"
    );
    let wrap = Issue {
        photo: Some(7),
        problem: Problem::OnWrap,
        ..issue
    };
    assert_eq!(wrap.problem.brief(), "frame on the wrap");
}

#[test]
fn a_font_that_is_missing_warns_once_a_spread() {
    let text = |id: u32, font: &str| {
        let r = Rect {
            x: 40.0,
            y: 40.0,
            w: 60.0,
            h: 12.0,
        };
        Element::Text(TextBox::new(id, r, "Our day", font, 18.0))
    };
    let mut sample = text(14, "Gone Two");
    if let Element::Text(t) = &mut sample {
        t.sample = true;
    }
    let boxes = vec![text(10, "Lora"), text(11, "Gone"), text(12, "Gone"), sample];
    let a = album(vec![spread(1, boxes), spread(2, vec![text(13, "Gone")])]);
    let all = preflight(
        &a,
        300,
        &facts(),
        &album_doc::Looks::builtin(),
        &album_doc::CustomFonts::bundled(),
    );
    let missing: Vec<_> = all
        .iter()
        .filter(|i| matches!(i.problem, Problem::MissingFont { .. }))
        .collect();
    assert_eq!(
        missing
            .iter()
            .map(|i| (i.spread, i.element))
            .collect::<Vec<_>>(),
        [(Some(0), Some(11)), (Some(1), Some(13))]
    );
    assert_eq!(missing[0].level, Level::Warning);
    assert_eq!(
        missing[0].message(),
        "Spread 1: the font \"Gone\" is not installed; the text prints in Poppins"
    );
    assert_eq!(missing[0].problem.brief(), "font Gone missing");
}
