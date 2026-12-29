use album_doc::{Crop, PhotoFrame, PhotoRef, Spread, TextBox, album_from_json};

use super::*;

/// 80 × 60 mm pages, two per spread, 3 mm bleed, 5 mm safe area, 4 mm gutter: the fold is at
/// 80 mm and the gutter runs from 76 to 84.
fn album(spreads: Vec<Spread>) -> Album {
    let mut album = album_from_json(include_bytes!("../../../fixtures/render/album.json")).unwrap();
    album.spreads = spreads;
    album
}

fn spread(id: u32, elements: Vec<Element>) -> Spread {
    Spread {
        id,
        background: Background::Color {
            color: "#ffffff".into(),
        },
        elements,
        template: None,
        chapter: None,
        design: None,
    }
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

/// A 40 × 30 mm frame at (10, 10) showing photo `shows`.
fn frame(id: u32, shows: u32) -> Element {
    let mut f = PhotoFrame::new(id, rect(10.0, 10.0, 40.0, 30.0));
    f.photo = photo(shows);
    Element::Photo(f)
}

fn photo(id: u32) -> Option<PhotoRef> {
    Some(PhotoRef {
        id,
        fp: String::new(),
    })
}

fn background(id: u32) -> Background {
    Background::Image {
        photo: photo(id).unwrap(),
        crop: Crop::default(),
        opacity: 1.0,
        color: "#ffffff".into(),
    }
}

/// The ids of the elements with `problem`.
fn elements_with(issues: Vec<Issue>, problem: Problem) -> Vec<u32> {
    issues
        .into_iter()
        .filter(|i| i.problem == problem)
        .map(|i| i.element.unwrap())
        .collect()
}

fn text(id: u32, r: Rect) -> Element {
    Element::Text(TextBox::new(id, r, "Anu & Rahul", "Lora", 18.0))
}

/// In a 40 × 30 mm frame: photo 1 (600 × 450) prints at 381 PPI, photo 2 (280 × 210) at 178,
/// photo 3 (200 × 150) at 127. Photo 4 is missing.
fn facts() -> HashMap<u32, PhotoFacts> {
    let f = |width, height, missing| PhotoFacts {
        width,
        height,
        missing,
    };
    HashMap::from([
        (1, f(600, 450, false)),
        (2, f(280, 210, false)),
        (3, f(200, 150, false)),
        (4, f(600, 450, true)),
    ])
}

fn problems(issues: &[Issue]) -> Vec<(Level, Option<u32>, Option<u32>, Problem)> {
    issues
        .iter()
        .map(|i| (i.level, i.spread, i.element, i.problem.clone()))
        .collect()
}

#[test]
fn a_clean_album_has_no_issues() {
    let a = album(vec![spread(
        1,
        vec![frame(10, 1), text(11, rect(10.0, 45.0, 50.0, 8.0))],
    )]);
    assert_eq!(
        preflight(
            &a,
            300,
            &facts(),
            &Looks::builtin(),
            &album_doc::CustomFonts::bundled()
        ),
        vec![]
    );
}

#[test]
fn missing_originals_are_errors() {
    let mut s = spread(1, vec![frame(10, 4), frame(11, 9)]);
    s.background = background(4);
    let issues = preflight(
        &album(vec![s]),
        300,
        &facts(),
        &Looks::builtin(),
        &album_doc::CustomFonts::bundled(),
    );
    let missing: Vec<_> = issues
        .iter()
        .filter(|i| i.problem == Problem::Missing)
        .map(|i| (i.level, i.element, i.photo))
        .collect();
    // The background first, then the frames; photo 9 is not in the library at all.
    assert_eq!(
        missing,
        vec![
            (Level::Error, None, Some(4)),
            (Level::Error, Some(10), Some(4)),
            (Level::Error, Some(11), Some(9))
        ]
    );
}

#[test]
fn low_resolution_warns_below_two_thirds_and_stops_below_half() {
    let mut zoomed = PhotoFrame::new(13, rect(10.0, 10.0, 40.0, 30.0));
    zoomed.photo = photo(1);
    zoomed.crop = Crop {
        cx: 0.5,
        cy: 0.5,
        zoom: 2.5,
    }; // 240 of photo 1's pixels across: 152 PPI
    let a = album(vec![spread(
        1,
        vec![
            frame(10, 1),
            frame(11, 2),
            frame(12, 3),
            Element::Photo(zoomed),
        ],
    )]);
    let low: Vec<_> = preflight(
        &a,
        300,
        &facts(),
        &Looks::builtin(),
        &album_doc::CustomFonts::bundled(),
    )
    .into_iter()
    .filter_map(|i| match i.problem {
        Problem::LowResolution { ppi, dpi } => {
            Some((i.element.unwrap(), i.level, ppi.round(), dpi))
        }
        _ => None,
    })
    .collect();
    assert_eq!(
        low,
        vec![
            (11, Level::Warning, 178.0, 300),
            (12, Level::Error, 127.0, 300),
            (13, Level::Warning, 152.0, 300)
        ]
    );
    // At 190 DPI every one of them is fine.
    assert!(
        preflight(
            &a,
            190,
            &facts(),
            &Looks::builtin(),
            &album_doc::CustomFonts::bundled()
        )
        .iter()
        .all(|i| !matches!(i.problem, Problem::LowResolution { .. }))
    );
    // Exactly two thirds is enough: photo 2 gives 200 PPI in a 35.56 mm wide frame.
    let mut exact = PhotoFrame::new(20, rect(10.0, 10.0, 35.56, 26.67));
    exact.photo = photo(2);
    assert_eq!(
        preflight(
            &album(vec![spread(1, vec![Element::Photo(exact)])]),
            300,
            &facts(),
            &Looks::builtin(),
            &album_doc::CustomFonts::bundled()
        ),
        vec![]
    );
}

#[test]
fn empty_frames_warn_unless_hidden() {
    let mut hidden = PhotoFrame::new(11, rect(60.0, 10.0, 10.0, 10.0));
    hidden.hidden = true;
    let a = album(vec![spread(
        1,
        vec![
            Element::Photo(PhotoFrame::new(10, rect(10.0, 10.0, 20.0, 20.0))),
            Element::Photo(hidden),
        ],
    )]);
    assert_eq!(
        problems(&preflight(
            &a,
            300,
            &facts(),
            &Looks::builtin(),
            &album_doc::CustomFonts::bundled()
        )),
        vec![(Level::Warning, Some(0), Some(10), Problem::EmptyFrame)]
    );
}

#[test]
fn text_past_the_safe_area_warns() {
    let mut rotated = TextBox::new(13, rect(90.0, 20.0, 60.0, 10.0), "With love", "Lora", 18.0);
    rotated.rotation = 30.0; // its top corner reaches above the trim
    rotated.rect.y = 12.0;
    let mut hidden = TextBox::new(14, rect(0.0, 0.0, 20.0, 5.0), "hidden", "Lora", 12.0);
    hidden.hidden = true;
    let blank = TextBox::new(15, rect(0.0, 0.0, 20.0, 5.0), "  ", "Lora", 12.0);
    let mut sample = TextBox::new(16, rect(0.0, 0.0, 20.0, 5.0), "Names", "Lora", 12.0);
    sample.sample = true; // does not print, so nothing to warn about
    let a = album(vec![spread(
        1,
        vec![
            text(10, rect(5.0, 5.0, 60.0, 50.0)), // exactly on the safe lines
            text(11, rect(3.0, 20.0, 30.0, 10.0)), // 2 mm too far left
            text(12, rect(100.0, 50.0, 40.0, 8.0)), // 3 mm too low
            Element::Text(rotated),
            Element::Text(hidden),
            Element::Text(blank),
            Element::Text(sample),
        ],
    )]);
    assert_eq!(
        elements_with(
            preflight(
                &a,
                300,
                &facts(),
                &Looks::builtin(),
                &album_doc::CustomFonts::bundled()
            ),
            Problem::OutsideSafeArea
        ),
        vec![11, 12, 13]
    );
}

#[test]
fn text_in_the_gutter_warns_on_two_page_spreads() {
    let elements = vec![
        text(10, rect(30.0, 20.0, 46.0, 10.0)), // ends where the gutter starts
        text(11, rect(70.0, 20.0, 20.0, 10.0)), // across the fold
        text(12, rect(83.0, 35.0, 20.0, 10.0)), // 1 mm into the right-hand gutter
    ];
    let a = album(vec![spread(1, elements.clone())]);
    assert_eq!(
        elements_with(
            preflight(
                &a,
                300,
                &facts(),
                &Looks::builtin(),
                &album_doc::CustomFonts::bundled()
            ),
            Problem::InGutter
        ),
        vec![11, 12]
    );
    // Single pages have no fold; a zero gutter checks nothing.
    let mut single = album(vec![spread(1, elements.clone())]);
    single.preset.pages_per_spread = 1;
    single.preset.page.w = 160.0;
    let mut none = album(vec![spread(1, elements)]);
    none.preset.gutter_mm = 0.0;
    for a in [single, none] {
        assert_eq!(
            elements_with(
                preflight(
                    &a,
                    300,
                    &facts(),
                    &Looks::builtin(),
                    &album_doc::CustomFonts::bundled()
                ),
                Problem::InGutter
            ),
            Vec::<u32>::new()
        );
    }
}

#[test]
fn photos_printed_more_than_once_warn_at_each_later_use() {
    let mut s2 = spread(2, vec![frame(20, 1)]);
    s2.background = background(1);
    let mut hidden = PhotoFrame::new(21, rect(60.0, 10.0, 40.0, 30.0));
    hidden.photo = photo(1);
    hidden.hidden = true;
    s2.elements.push(Element::Photo(hidden));
    let a = album(vec![spread(1, vec![frame(10, 1), frame(11, 2)]), s2]);
    let repeated: Vec<_> = preflight(
        &a,
        300,
        &facts(),
        &Looks::builtin(),
        &album_doc::CustomFonts::bundled(),
    )
    .into_iter()
    .filter(|i| matches!(i.problem, Problem::Repeated { .. }))
    .map(|i| (i.spread, i.element, i.problem))
    .collect();
    // The hidden frame does not print, so photo 1 prints three times.
    assert_eq!(
        repeated,
        vec![
            (Some(1), None, Problem::Repeated { uses: 3, first: 0 }),
            (Some(1), Some(20), Problem::Repeated { uses: 3, first: 0 }),
        ]
    );
}

#[test]
fn spread_count_outside_the_presets_limits_warns_first() {
    let mut a = album(vec![
        spread(
            1,
            vec![Element::Photo(PhotoFrame::new(
                10,
                rect(10.0, 10.0, 20.0, 20.0),
            ))],
        ),
        spread(2, vec![]),
    ]);
    assert!(
        preflight(
            &a,
            300,
            &facts(),
            &Looks::builtin(),
            &album_doc::CustomFonts::bundled()
        )
        .iter()
        .all(|i| !matches!(i.problem, Problem::SpreadCount { .. })),
        "no limits set"
    );
    a.preset.min_spreads = Some(3);
    a.preset.max_spreads = Some(10);
    let issues = preflight(
        &a,
        300,
        &facts(),
        &Looks::builtin(),
        &album_doc::CustomFonts::bundled(),
    );
    assert_eq!(
        issues[0].problem,
        Problem::SpreadCount {
            count: 2,
            min: Some(3),
            max: Some(10)
        }
    );
    assert_eq!((issues[0].level, issues[0].spread), (Level::Warning, None));
    assert_eq!(issues[1].problem, Problem::EmptyFrame);
    a.preset.min_spreads = Some(2);
    assert!(
        preflight(
            &a,
            300,
            &facts(),
            &Looks::builtin(),
            &album_doc::CustomFonts::bundled()
        )
        .iter()
        .all(|i| !matches!(i.problem, Problem::SpreadCount { .. }))
    );
    a.preset.max_spreads = Some(1);
    a.preset.min_spreads = None;
    assert_eq!(
        preflight(
            &a,
            300,
            &facts(),
            &Looks::builtin(),
            &album_doc::CustomFonts::bundled()
        )[0]
        .problem,
        Problem::SpreadCount {
            count: 2,
            min: None,
            max: Some(1)
        }
    );
}

#[test]
fn rotated_bounds() {
    let b = bounds(rect(0.0, 0.0, 20.0, 10.0), 90.0);
    assert!(
        (b.x - 5.0).abs() < 1e-9
            && (b.y + 5.0).abs() < 1e-9
            && (b.w - 10.0).abs() < 1e-9
            && (b.h - 20.0).abs() < 1e-9
    );
    assert_eq!(
        bounds(rect(1.0, 2.0, 3.0, 4.0), 0.0),
        rect(1.0, 2.0, 3.0, 4.0)
    );
}

#[path = "preflight_text_tests.rs"]
mod text_tests;

#[test]
fn a_look_the_project_does_not_have_warns() {
    let looked = |id: u32, look: &str| {
        let Element::Photo(mut f) = frame(id, 1) else {
            unreachable!()
        };
        f.adjust = Some(album_doc::Adjust {
            look: Some(look.into()),
            ..album_doc::Adjust::default()
        });
        Element::Photo(f)
    };
    let dir = tempfile::tempdir().unwrap();
    let cube = format!("LUT_3D_SIZE 2\n{}", "0.5 0.5 0.5\n".repeat(8));
    std::fs::write(dir.path().join("night.cube"), cube).unwrap();
    let a = album(vec![spread(
        1,
        vec![looked(10, "sepia"), looked(11, "night"), looked(12, "gone")],
    )]);
    let missing = |looks: &Looks| {
        preflight(&a, 300, &facts(), looks, &album_doc::CustomFonts::bundled())
            .into_iter()
            .filter(|i| matches!(i.problem, Problem::MissingLook { .. }))
            .collect::<Vec<_>>()
    };
    let with_project = missing(&Looks::load(dir.path()));
    assert_eq!(with_project.len(), 1);
    let issue = &with_project[0];
    assert_eq!(
        (issue.level, issue.element, issue.photo),
        (Level::Warning, Some(12), Some(1))
    );
    assert_eq!(
        issue.message(),
        "Spread 1: photo 1's look \"gone\" is not in this project; it prints without it"
    );
    assert_eq!(issue.problem.brief(), "look gone missing");
    assert_eq!(
        missing(&Looks::builtin()).len(),
        2,
        "night is the project's own"
    );
}
