//! Auto Build with album designs: how many, how varied, without words unless asked for, and
//! Simple as it always was.

use super::*;
use crate::{Mix, SpreadReport, TITLE, Title};

/// FNV-1a, for a build in one number.
fn digest(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Every spread's layout and photos, in stacking order.
fn told(b: &Build) -> String {
    b.album
        .spreads
        .iter()
        .map(|s| format!("{:?} {:?}\n", s.template, placed_in(s)))
        .collect()
}

#[test]
fn simple_builds_the_album_it_always_did() {
    let photos = shoot(200, 4, 5, false);
    // As built before there were album designs in it.
    for (preset, style, seed, was) in [
        ("sheet-12x36", "editorial", 1, 0x83ed_4c85_dd97_387c),
        ("square-12", "royal-heritage", 2, 0xe10b_9fa2_0908_ddc2),
        ("a4-landscape", "kids-playful", 3, 0x1819_62e6_d7c4_6e07),
    ] {
        let options = BuildOptions {
            seed,
            title: Some(Title {
                text: "A & B".into(),
                subtitle: Some("1 May 2026".into()),
            }),
            ..BuildOptions::default()
        };
        let b = run(&album(preset, style), &photos, &options);
        assert_eq!(digest(&told(&b)), was, "{preset} {style}");
        assert!(b.spreads.iter().all(|s| !s.design));
        assert!(b.album.spreads.iter().all(|s| s.design.is_none()));
    }
}

fn options(designs: Mix, seed: u64) -> BuildOptions {
    BuildOptions {
        designs,
        seed,
        ..BuildOptions::default()
    }
}

/// The spreads after the title and the chapters' opening photos.
fn runs(b: &Build) -> Vec<&SpreadReport> {
    b.spreads
        .iter()
        .filter(|s| !s.hero && s.layout != TITLE)
        .collect()
}

#[test]
fn a_creative_album_is_nearly_all_designs_and_hardly_repeats_one() {
    let base = album("sheet-12x36", "royal-heritage");
    let photos = shoot(250, 5, 3, false);
    let b = run(&base, &photos, &options(Mix::Creative, 1));
    check_whole(&b, &base, &photos);
    let runs = runs(&b);
    let designs: Vec<&str> = runs
        .iter()
        .filter(|s| s.design)
        .map(|s| s.layout.as_str())
        .collect();
    assert!(designs.len() * 10 >= runs.len() * 8, "{designs:?}");
    let different: HashSet<&str> = designs.iter().copied().collect();
    assert!(different.len() * 10 >= designs.len() * 9, "{designs:?}");
    for id in &designs {
        assert!(Library::album_designs().get(id).is_some(), "{id}");
    }
    assert_eq!(b, run(&base, &photos, &options(Mix::Creative, 1)));
    let other = run(&base, &photos, &options(Mix::Creative, 2));
    assert_ne!(told(&b), told(&other), "another seed, other designs");
}

#[test]
fn a_design_comes_back_only_when_all_that_suit_are_used() {
    let preset = album("square-12", "editorial").preset;
    let tokens = tokens_for("editorial", &preset);
    let fits = Library::builtin().fitting(&preset, "editorial");
    let plan = Planner::new(&fits, &preset, &tokens, 9)
        .unwrap()
        .with_designs(Mix::Creative, false, "editorial");
    let group: Vec<PhotoInfo> = shoot(4, 1, 2, false).into_iter().map(|p| p.info).collect();
    let mut used = HashMap::new();
    let picks: Vec<String> = (0..60)
        .map(|at| {
            let id = plan
                .choose_design(&group, &used, at)
                .unwrap()
                .layout
                .id
                .clone();
            *used.entry(id.clone()).or_insert(0) += 1;
            id
        })
        .collect();
    let all: HashSet<&String> = picks.iter().collect();
    assert!((4..=30).contains(&all.len()), "{all:?}");
    for round in picks.chunks_exact(all.len()) {
        let these: HashSet<&String> = round.iter().collect();
        assert_eq!(these, all, "each once a round");
    }
}

#[test]
fn a_mixed_album_takes_turns() {
    let base = album("square-12", "kids-playful");
    let photos = shoot(160, 4, 11, false);
    let b = run(&base, &photos, &options(Mix::Mixed, 1));
    check_whole(&b, &base, &photos);
    assert!(
        !b.spreads.windows(2).any(|w| w[0].design && w[1].design),
        "never two designs side by side"
    );
    let designs = b.spreads.iter().filter(|s| s.design).count();
    assert!(designs * 10 >= b.spreads.len() * 4, "{designs}");
}

#[test]
fn words_come_only_when_asked_for() {
    let base = album("sheet-12x36", "editorial");
    let photos = shoot(200, 4, 1, false);
    let texts = |b: &Build| {
        b.album
            .spreads
            .iter()
            .flat_map(|s| &s.elements)
            .filter(|e| matches!(e, Element::Text(_)))
            .count()
    };
    let colors = |refs: &[Option<PhotoRef>], tokens: &crate::Tokens| crate::Look {
        palette: crate::Palette::of_style(tokens),
        thumbs: vec![None; refs.len()],
    };
    let mut o = options(Mix::Creative, 1);
    let make =
        |o: &BuildOptions| build(&base, &photos, o, Library::builtin(), Some(&colors)).unwrap();
    assert_eq!(texts(&make(&o)), 0);
    o.words = true;
    let b = make(&o);
    check_whole(&b, &base, &photos);
    assert!(texts(&b) > 0);
    for e in b.album.spreads.iter().flat_map(|s| &s.elements) {
        if let Element::Text(t) = e {
            assert!(t.sample, "words to type over, never printed");
        }
    }
}

#[test]
fn designs_print_whole_and_sharp_enough_on_every_preset_and_style() {
    let photos = shoot(90, 3, 6, false);
    for preset in builtin_presets() {
        for style in styles_with_tokens() {
            let base = album(&preset.id, style);
            let b = run(&base, &photos, &options(Mix::Creative, 4));
            check_whole(&b, &base, &photos);
            for (s, r) in b.album.spreads.iter().zip(&b.spreads) {
                let what = format!("{} {style} {}", preset.id, r.layout);
                assert!(r.min_ppi >= f64::from(preset.dpi) / 2.0, "{what}");
                let empty = s
                    .elements
                    .iter()
                    .any(|e| matches!(e, Element::Photo(f) if f.photo.is_none()));
                assert!(!empty, "{what}: an empty frame");
                if preset.binding == album_doc::Binding::PressBook && r.design {
                    let l = Library::album_designs().get(&r.layout).unwrap();
                    assert!(!l.fold, "{what}: across a press book's fold");
                }
            }
        }
    }
}

#[test]
fn small_photos_get_designs_too() {
    let mut photos = shoot(40, 4, 3, false);
    for p in &mut photos {
        let wide = p.info.width > p.info.height;
        (p.info.width, p.info.height) = if wide { (2400, 1600) } else { (1600, 2400) };
    }
    let base = album("square-12", "royal-heritage");
    let b = run(&base, &photos, &options(Mix::Creative, 1));
    check_whole(&b, &base, &photos);
    let runs = runs(&b);
    let designs = runs.iter().filter(|s| s.design).count();
    assert!(designs * 2 > runs.len(), "{designs} of {}", runs.len());
}

#[test]
fn a_chapters_designs_share_their_colours_and_keep_their_look_mark() {
    let base = album("sheet-12x36", "minimal-classic");
    let photos = shoot(160, 2, 8, false);
    // A colour of its own for every set of photos, so only a shared palette gives one a chapter.
    let colors = |refs: &[Option<PhotoRef>], tokens: &crate::Tokens| {
        let n: u32 = refs.iter().flatten().map(|p| p.id).sum();
        let color = format!("#{:06X}", n * 97 % 0x00FF_FFFF);
        crate::Look {
            palette: crate::Palette {
                soft: color.clone(),
                accent: color.clone(),
                deep: color,
                ..crate::Palette::of_style(tokens)
            },
            thumbs: vec![None; refs.len()],
        }
    };
    let b = build(
        &base,
        &photos,
        &options(Mix::Creative, 1),
        Library::builtin(),
        Some(&colors),
    )
    .unwrap();
    let preview = run(&base, &photos, &options(Mix::Creative, 1));
    assert_eq!(b.spreads, preview.spreads, "colours change no layout");
    let mut dressed = 0;
    for c in &b.chapters {
        let mut found = HashSet::new();
        for s in &b.album.spreads[c.first..c.first + c.spreads] {
            let Some(mark) = &s.design else { continue };
            dressed += 1;
            for e in s.elements.iter().filter(|e| mark.placed.contains(&e.id())) {
                if let Element::Shape(shape) = e {
                    found.extend(shape.fill.clone());
                }
            }
        }
        for plain in ["#000000", "#FFFFFF", b_paper(&base)] {
            found.remove(plain);
        }
        assert!(found.len() <= 1, "{}: {found:?}", c.name);
    }
    assert!(dressed > 3, "{dressed}");
}

fn b_paper(base: &Album) -> &'static str {
    match &crate::tokens(&base.style).background {
        album_doc::Background::Color { color } => color,
        _ => "",
    }
}
