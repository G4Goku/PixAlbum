//! Auto Build with a blueprint's chapters and a title spread.

use super::*;
use crate::{TITLE, Title, blueprint};

fn kerala() -> Vec<ChapterPlan> {
    blueprint("kerala-hindu-wedding").unwrap().chapter_plans()
}

fn title() -> Option<Title> {
    Some(Title {
        text: "Anjali & Rahul".into(),
        subtitle: Some("24 December 2026".into()),
    })
}

fn hold(base: &Album) -> usize {
    Library::builtin()
        .fitting(&base.preset, &base.style)
        .iter()
        .map(|f| f.slots.len())
        .max()
        .unwrap()
}

#[test]
fn blueprint_chapters_name_the_day_and_the_title_opens_it() {
    let base = album("square-12", "royal-heritage");
    let photos = shoot(120, 6, 3, false);
    let options = BuildOptions {
        seed: 4,
        chapters: kerala(),
        title: title(),
        ..BuildOptions::default()
    };
    let b = run(&base, &photos, &options);
    check_whole(&b, &base, &photos);
    let names: Vec<&str> = b.chapters.iter().map(|c| c.name.as_str()).collect();
    let titles: Vec<String> = kerala().into_iter().map(|p| p.name).collect();
    assert_eq!(names, titles, "six events, six chapters in order");

    let first = &b.album.spreads[0];
    assert_eq!(first.template.as_deref(), Some(TITLE));
    assert_eq!(first.chapter, None);
    let texts: Vec<&str> = first
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::Text(t) => Some(t.text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["Anjali & Rahul", "24 December 2026"]);
    assert_eq!(b.spreads[0].layout, TITLE);
    assert_eq!(b.chapters[0].first, 1, "the title spread comes first");
    assert!(b.low_ppi.iter().all(|l| l.spread >= 1));

    let most = hold(&base);
    for (c, plan) in b.chapters.iter().zip(kerala()) {
        let (lo, hi) = plan.spreads.unwrap();
        assert!(c.spreads >= lo, "{}: {} spreads", c.name, c.spreads);
        assert!(
            c.spreads <= hi.max(c.photos.div_ceil(most)),
            "{}: {} spreads for {} photos",
            c.name,
            c.spreads,
            c.photos
        );
    }
    assert!(b.left_out.iter().all(|l| l.why == LeftOutWhy::TooSmall));
}

#[test]
fn a_short_shoot_is_split_at_its_largest_gaps_or_named_from_both_ends() {
    let base = album("square-12", "editorial");
    let options = BuildOptions {
        chapters: kerala(),
        ..BuildOptions::default()
    };
    let b = run(&base, &shoot(90, 2, 8, false), &options);
    assert_eq!(
        b.chapters.len(),
        6,
        "two events split to the blueprint's six"
    );
    assert!(b.chapters.iter().all(|c| c.photos >= 3));

    let few = shoot(8, 1, 2, false);
    let b = run(&base, &few, &options);
    let names: Vec<&str> = b.chapters.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["Getting ready", "Reception"]);
}

#[test]
fn a_requested_count_includes_the_title_spread() {
    let base = album("sheet-12x36", "editorial");
    let photos = shoot(100, 4, 6, false);
    let b = run(
        &base,
        &photos,
        &BuildOptions {
            spreads: Some(20),
            chapters: kerala(),
            title: title(),
            ..BuildOptions::default()
        },
    );
    check_whole(&b, &base, &photos);
    assert_eq!(b.album.spreads.len(), 20);
    assert_eq!(b.spreads[0].layout, TITLE);

    let err = |spreads, n| {
        build(
            &base,
            &shoot(n, 1, 1, false),
            &BuildOptions {
                spreads: Some(spreads),
                title: title(),
                ..BuildOptions::default()
            },
            Library::builtin(),
            None,
        )
        .unwrap_err()
    };
    assert_eq!(err(1, 10), BuildError::Spreads);
    assert_eq!(
        err(12, 10),
        BuildError::TooFewPhotos {
            photos: 10,
            most: 11
        }
    );

    let blank = BuildOptions {
        title: Some(Title {
            text: "  ".into(),
            subtitle: None,
        }),
        ..BuildOptions::default()
    };
    let b = run(&base, &photos, &blank);
    assert_ne!(
        b.spreads[0].layout, TITLE,
        "a blank title makes no title spread"
    );
}
