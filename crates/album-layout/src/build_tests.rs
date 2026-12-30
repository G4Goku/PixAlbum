use std::collections::{HashMap, HashSet};

use album_doc::{Album, Element, NewAlbum, PhotoRef, builtin_presets};

use super::*;
use crate::{Region, styles_with_tokens};

#[path = "build_plan_tests.rs"]
mod plans;

#[path = "build_keep_tests.rs"]
mod keeps;

#[path = "build_design_tests.rs"]
mod designs;

const MIN: i64 = 60 * 1000;

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        self.0 >> 33
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn unit(&mut self) -> f64 {
        self.below(10_000) as f64 / 10_000.0
    }
}

/// A day of `events` events, two hours apart, with photos 15–45 s apart: mostly 24 MP
/// landscapes, about a third portraits, some 4 MP ones; stars 0–5, about one in ten picked.
/// With `faces`, each photo has one or two faces in the upper middle.
fn shoot(n: usize, events: usize, seed: u64, faces: bool) -> Vec<BuildPhoto> {
    let mut r = Lcg(seed);
    let per = n.div_ceil(events);
    let mut t = 0;
    (0..n)
        .map(|i| {
            if i % per == 0 {
                t = (i / per) as i64 * 120 * MIN;
            }
            t += 15_000 + r.below(30_000) as i64;
            let (width, height) = match r.below(20) {
                0..=11 => (6000, 4000),
                12..=17 => (4000, 6000),
                _ => (2400, 1600),
            };
            let mut found = Vec::new();
            if faces {
                let wide = width > height;
                let w = if wide { 0.07 } else { 0.11 } + 0.03 * r.unit();
                let h = w * f64::from(width) / f64::from(height);
                let x = 0.36 + 0.12 * r.unit();
                let y = 0.2 + 0.12 * r.unit();
                found.push(Region { x, y, w, h });
                if r.below(3) == 0 {
                    found.push(Region {
                        x: x + w + 0.02,
                        y,
                        w,
                        h,
                    });
                }
            }
            BuildPhoto {
                photo: PhotoRef {
                    id: 100 + i as u32,
                    fp: format!("fp{i}"),
                },
                taken_ms: Some(t),
                info: PhotoInfo {
                    width,
                    height,
                    faces: found,
                    rating: r.below(6) as u8,
                    pick: r.below(10) == 0,
                    ..PhotoInfo::default()
                },
            }
        })
        .collect()
}

fn album(preset: &str, style: &str) -> Album {
    let preset = builtin_presets()
        .iter()
        .find(|p| p.id == preset)
        .unwrap()
        .clone();
    let spec = NewAlbum {
        name: "Test".into(),
        event: "other".into(),
        style: style.into(),
        preset,
        spreads: 8,
    };
    Album::new("a1".into(), spec, 0.0).unwrap()
}

fn run(base: &Album, photos: &[BuildPhoto], options: &BuildOptions) -> Build {
    build(base, photos, options, Library::builtin(), None).unwrap()
}

fn placed(album: &Album) -> Vec<u32> {
    album
        .spreads
        .iter()
        .flat_map(|s| &s.elements)
        .filter_map(|e| match e {
            Element::Photo(f) => f.photo.as_ref().map(|p| p.id),
            _ => None,
        })
        .collect()
}

/// Every photo placed once or left out, never both or twice; the album is valid.
fn check_whole(b: &Build, base: &Album, photos: &[BuildPhoto]) {
    b.album.check().unwrap();
    let ids = placed(&b.album);
    let unique: HashSet<u32> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len(), "a photo is placed twice");
    let out: HashSet<u32> = b.left_out.iter().map(|l| l.photo).collect();
    assert_eq!(out.len(), b.left_out.len(), "a photo is left out twice");
    assert!(unique.is_disjoint(&out));
    let all: HashSet<u32> = photos.iter().map(|p| p.photo.id).collect();
    assert_eq!(&unique | &out, all);
    assert_eq!(b.spreads.len(), b.album.spreads.len());
    let new_ids = b
        .album
        .spreads
        .iter()
        .flat_map(|s| std::iter::once(s.id).chain(s.elements.iter().map(Element::id)));
    assert!(new_ids.into_iter().all(|id| id >= base.next_id));
}

#[test]
fn the_same_seed_gives_the_same_album_and_another_a_variation() {
    let base = album("sheet-12x36", "editorial");
    let photos = shoot(120, 4, 7, false);
    let one = BuildOptions {
        seed: 1,
        ..BuildOptions::default()
    };
    let a = run(&base, &photos, &one);
    assert_eq!(a, run(&base, &photos, &one));
    check_whole(&a, &base, &photos);
    let b = run(&base, &photos, &BuildOptions { seed: 2, ..one });
    let layouts = |b: &Build| {
        b.spreads
            .iter()
            .map(|s| s.layout.clone())
            .collect::<Vec<_>>()
    };
    assert_ne!(layouts(&a), layouts(&b), "another seed varies the layouts");
    assert_eq!(placed(&a.album).len(), placed(&b.album).len());
}

#[test]
fn chapters_follow_the_day_and_heroes_open_them() {
    let base = album("sheet-12x36", "minimal-classic");
    let photos = shoot(90, 3, 3, false);
    let b = run(&base, &photos, &BuildOptions::default());
    check_whole(&b, &base, &photos);
    assert!(
        b.left_out.is_empty(),
        "the pacing makes room: {:?}",
        b.left_out
    );
    assert_eq!(b.chapters.len(), 3);
    let time: HashMap<u32, i64> = photos
        .iter()
        .map(|p| (p.photo.id, p.taken_ms.unwrap()))
        .collect();
    let mut last = i64::MIN;
    for (c, ch) in b.chapters.iter().enumerate() {
        let spreads = &b.album.spreads[ch.first..ch.first + ch.spreads];
        assert!(
            spreads
                .iter()
                .all(|s| s.chapter.as_deref() == Some(ch.name.as_str()))
        );
        assert!(
            b.spreads[ch.first].hero,
            "chapter {c} opens with a hero spread"
        );
        assert!(
            b.spreads[ch.first + 1..ch.first + ch.spreads]
                .iter()
                .all(|r| !r.hero)
        );
        for s in &spreads[1..] {
            assert!(
                placed_in(s).len() >= 2,
                "only a hero spread holds a single photo"
            );
            let times: Vec<i64> = placed_in(s).iter().map(|id| time[id]).collect();
            let (lo, hi) = (*times.iter().min().unwrap(), *times.iter().max().unwrap());
            assert!(lo >= last, "spreads follow the day");
            last = hi;
        }
    }
    let total: usize = b.chapters.iter().map(|c| c.photos).sum();
    assert_eq!(total, 90);
}

fn placed_in(s: &album_doc::Spread) -> Vec<u32> {
    s.elements
        .iter()
        .filter_map(|e| match e {
            Element::Photo(f) => f.photo.as_ref().map(|p| p.id),
            _ => None,
        })
        .collect()
}

#[test]
fn a_requested_count_is_kept_and_the_lowest_rated_stay_out() {
    let base = album("sheet-12x36", "minimal-classic");
    let photos = shoot(200, 5, 11, false);
    let options = BuildOptions {
        spreads: Some(20),
        ..BuildOptions::default()
    };
    let b = run(&base, &photos, &options);
    check_whole(&b, &base, &photos);
    assert_eq!(b.album.spreads.len(), 20);
    assert!(b.left_out.iter().all(|l| l.why == LeftOutWhy::NoRoom));
    assert!(
        b.left_out.len() >= 200 - 20 * 6,
        "Minimal Classic holds 6 a spread"
    );
    let info: HashMap<u32, &PhotoInfo> = photos.iter().map(|p| (p.photo.id, &p.info)).collect();
    let ids = placed(&b.album);
    assert!(
        photos
            .iter()
            .filter(|p| p.info.pick)
            .all(|p| ids.contains(&p.photo.id)),
        "picks are kept"
    );
    let mean = |ids: &mut dyn Iterator<Item = u32>| {
        let r: Vec<f64> = ids.map(|id| f64::from(info[&id].rating)).collect();
        r.iter().sum::<f64>() / r.len() as f64
    };
    let kept = mean(&mut ids.iter().copied());
    let out = mean(&mut b.left_out.iter().map(|l| l.photo));
    assert!(out + 1.0 < kept, "left out {out:.1} stars, kept {kept:.1}");
}

#[test]
fn no_photo_prints_below_half_the_dpi_on_any_preset_or_style() {
    let mut photos = shoot(60, 3, 5, false);
    photos[7].info.width = 300;
    photos[7].info.height = 200;
    for preset in builtin_presets() {
        for style in styles_with_tokens() {
            let base = album(&preset.id, style);
            let b = run(&base, &photos, &BuildOptions::default());
            check_whole(&b, &base, &photos);
            let floor = f64::from(preset.dpi) / 2.0;
            for r in &b.spreads {
                assert!(
                    r.min_ppi >= floor,
                    "{} {style}: {} at {:.0} PPI",
                    preset.id,
                    r.layout,
                    r.min_ppi
                );
            }
            assert!(
                b.low_ppi
                    .iter()
                    .all(|l| l.ppi >= floor && l.ppi < f64::from(preset.dpi))
            );
            assert!(
                b.left_out
                    .iter()
                    .any(|l| l.photo == 107 && l.why == LeftOutWhy::TooSmall),
                "{} {style}: a 300 × 200 photo is too small",
                preset.id
            );
        }
    }
    for preset in ["square-10", "a3-landscape"] {
        for seed in 1..=3 {
            let photos = shoot(150, 4, seed, false);
            let base = album(preset, "royal-heritage");
            let b = run(
                &base,
                &photos,
                &BuildOptions {
                    seed,
                    ..BuildOptions::default()
                },
            );
            check_whole(&b, &base, &photos);
            assert!(b.spreads.iter().all(|r| r.min_ppi >= 150.0));
        }
    }
}

#[test]
fn faces_stay_whole_and_out_of_the_gutter() {
    for (preset, style) in [
        ("sheet-12x36", "editorial"),
        ("square-12", "minimal-classic"),
        ("portrait-12x15", "modern-bold"),
    ] {
        let base = album(preset, style);
        let photos = shoot(120, 4, 21, true);
        let b = run(&base, &photos, &BuildOptions::default());
        check_whole(&b, &base, &photos);
        let cut: usize = b.spreads.iter().map(|r| r.faces_cut).sum();
        let gutter: usize = b.spreads.iter().map(|r| r.faces_in_gutter).sum();
        assert_eq!((cut, gutter), (0, 0), "{preset} {style}");
    }
}

#[test]
fn requests_it_cannot_meet_are_refused() {
    let base = album("square-12", "editorial");
    let photos = shoot(10, 1, 1, false);
    let err = |photos: &[BuildPhoto], spreads: Option<usize>| {
        build(
            &base,
            photos,
            &BuildOptions {
                spreads,
                ..BuildOptions::default()
            },
            Library::builtin(),
            None,
        )
        .unwrap_err()
    };
    assert_eq!(err(&[], None), BuildError::NoPhotos);
    assert_eq!(err(&photos, Some(0)), BuildError::Spreads);
    assert_eq!(err(&photos, Some(501)), BuildError::Spreads);
    assert_eq!(
        err(&photos, Some(11)),
        BuildError::TooFewPhotos {
            photos: 10,
            most: 10
        }
    );
    let mut tiny = photos.clone();
    for p in &mut tiny {
        p.info.width = 120;
        p.info.height = 80;
    }
    assert_eq!(err(&tiny, None), BuildError::TooSmall);
}

#[test]
fn neighbouring_spreads_differ_in_layout() {
    let photos = shoot(400, 4, 9, false);
    let options = BuildOptions {
        spreads: Some(30),
        ..BuildOptions::default()
    };
    let mut found = Vec::new();
    for preset in builtin_presets() {
        for style in styles_with_tokens() {
            let b = run(&album(&preset.id, style), &photos, &options);
            for w in b.spreads.windows(2).filter(|w| w[0].layout == w[1].layout) {
                found.push(format!("{} {style} {}", preset.id, w[0].layout));
            }
        }
    }
    assert!(found.is_empty(), "{found:#?}");
}
