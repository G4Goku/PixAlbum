use album_doc::{NewAlbum, PhotoFrame, PhotoRef, Spread, builtin_presets};

use super::*;
use crate::{BuildOptions, BuildPhoto, Title, build};

const MIN: i64 = 60 * 1000;

fn preset(id: &str) -> Preset {
    builtin_presets()
        .iter()
        .find(|p| p.id == id)
        .unwrap()
        .clone()
}

/// `n` photos over three events: 24 MP landscapes, every third a portrait.
fn shoot(n: u32) -> Vec<BuildPhoto> {
    (1..=n)
        .map(|id| {
            let (width, height) = if id % 3 == 0 {
                (4000, 6000)
            } else {
                (6000, 4000)
            };
            BuildPhoto {
                photo: PhotoRef {
                    id,
                    fp: format!("fp{id}"),
                },
                taken_ms: Some(i64::from(id / 20) * 180 * MIN + i64::from(id) * 20_000),
                info: PhotoInfo {
                    width,
                    height,
                    ..PhotoInfo::default()
                },
            }
        })
        .collect()
}

fn infos(photos: &[BuildPhoto]) -> HashMap<u32, PhotoInfo> {
    photos
        .iter()
        .map(|p| (p.photo.id, p.info.clone()))
        .collect()
}

/// An Auto-Built album of `photos` on `preset`, opened by a title spread.
fn album(preset_id: &str, style: &str, photos: &[BuildPhoto]) -> Album {
    let spec = NewAlbum {
        name: "Anu & Rahul".into(),
        event: "wedding-kerala".into(),
        style: style.into(),
        preset: preset(preset_id),
        spreads: 1,
    };
    let base = Album::new("a1".into(), spec, 0.0).unwrap();
    let options = BuildOptions {
        title: Some(Title {
            text: "Anu & Rahul".into(),
            subtitle: Some("24 December 2026".into()),
        }),
        ..BuildOptions::default()
    };
    build(&base, photos, &options, Library::builtin(), None)
        .unwrap()
        .album
}

fn photo_ids(s: &Spread) -> Vec<u32> {
    let mut ids: Vec<u32> = s
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::Photo(f) => f.photo.as_ref().map(|p| p.id),
            _ => None,
        })
        .collect();
    ids.sort_unstable();
    ids
}

fn texts(s: &Spread) -> Vec<(String, f64)> {
    s.elements
        .iter()
        .filter_map(|e| match e {
            Element::Text(t) => Some((t.text.clone(), t.size_pt)),
            _ => None,
        })
        .collect()
}

/// Same spreads, photos and words; a valid album on the new preset, every frame inside it.
fn check_copy(src: &Album, copy: &Reflowed, to: &Preset) {
    let a = &copy.album;
    a.check().unwrap();
    assert_eq!(&a.preset, to);
    assert_eq!(a.spreads.len(), src.spreads.len());
    let bleed = to.spread_with_bleed();
    for (old, new) in src.spreads.iter().zip(&a.spreads) {
        assert_eq!(old.id, new.id);
        assert_eq!(old.background, new.background);
        assert_eq!(old.chapter, new.chapter);
        assert_eq!(
            photo_ids(old),
            photo_ids(new),
            "spread {} keeps its photos",
            old.id
        );
        let words = |s: &Spread| texts(s).into_iter().map(|t| t.0).collect::<Vec<_>>();
        assert_eq!(words(old), words(new));
        for e in &new.elements {
            if let Element::Photo(f) = e {
                let r = f.rect;
                let b = to.bleed_mm + 0.01;
                assert!(r.x >= -b && r.y >= -b, "{r:?}");
                assert!(r.x + r.w <= bleed.w - to.bleed_mm + b, "{r:?}");
                assert!(r.y + r.h <= bleed.h - to.bleed_mm + b, "{r:?}");
            }
        }
    }
}

fn with_frames(src: &Album) -> usize {
    src.spreads
        .iter()
        .filter(|s| s.elements.iter().any(|e| matches!(e, Element::Photo(_))))
        .count()
}

#[test]
fn the_same_shape_keeps_every_layout_and_crop() {
    let photos = shoot(60);
    let src = album("square-12", "royal-heritage", &photos);
    let to = preset("square-8");
    let copy = reflow(&src, &to, &infos(&photos), Library::builtin());
    check_copy(&src, &copy, &to);
    assert_eq!(
        (copy.kept, copy.changed, copy.scaled),
        (with_frames(&src), 0, 0)
    );
    for (old, new) in src.spreads.iter().zip(&copy.album.spreads) {
        assert_eq!(old.template, new.template);
        let crops = |s: &Spread| -> HashMap<u32, album_doc::Crop> {
            s.elements
                .iter()
                .filter_map(|e| match e {
                    Element::Photo(f) => f.photo.as_ref().map(|p| (p.id, f.crop)),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(crops(old), crops(new), "spread {} keeps its crops", old.id);
    }
}

#[test]
fn another_shape_lays_the_photos_out_again_and_scales_the_text() {
    let photos = shoot(80);
    let src = album("sheet-12x36", "editorial", &photos);
    let to = preset("square-12");
    let copy = reflow(&src, &to, &infos(&photos), Library::builtin());
    check_copy(&src, &copy, &to);
    assert_eq!(copy.kept + copy.changed + copy.scaled, with_frames(&src));
    assert_eq!(copy.scaled, 0, "a layout takes every spread's photos");
    assert!(
        copy.changed > 0,
        "a 12 × 36 sheet's layouts do not all fit a square book"
    );
    let (old, new) = (src.preset.spread(), to.spread());
    let k = (new.w / old.w).min(new.h / old.h);
    let (a, b) = (texts(&src.spreads[0]), texts(&copy.album.spreads[0]));
    assert!(!a.is_empty(), "the title spread has text");
    for ((_, before), (_, after)) in a.iter().zip(&b) {
        assert!((after - before * k).abs() < 1e-9, "{before} → {after}");
    }
    assert_eq!(copy.album.next_id, {
        let new_frames: usize = copy.album.spreads[1..]
            .iter()
            .map(|s| s.elements.len())
            .sum();
        src.next_id + new_frames as u32
    });
}

#[test]
fn spreads_without_a_layout_and_locked_frames_are_scaled_as_they_are() {
    let photos = shoot(30);
    let spec = NewAlbum {
        name: "Mini".into(),
        event: "other".into(),
        style: "editorial".into(),
        preset: preset("sheet-12x36"),
        spreads: 3,
    };
    let mut src = Album::new("a2".into(), spec, 0.0).unwrap();
    // Spread 1: 30 frames, more than any layout holds. Spread 2: one locked frame.
    let mut frame = |i: u32, x: f64, locked: bool| {
        let mut f = PhotoFrame::new(
            src.next_id,
            Rect {
                x,
                y: 20.0,
                w: 25.0,
                h: 20.0,
            },
        );
        src.next_id += 1;
        f.photo = Some(PhotoRef {
            id: i,
            fp: format!("fp{i}"),
        });
        f.locked = locked;
        Element::Photo(f)
    };
    let many: Vec<Element> = (1..=30)
        .map(|i| frame(i, f64::from(i) * 28.0, false))
        .collect();
    let locked = frame(1, 100.0, true);
    src.spreads[0].elements = many;
    src.spreads[1].elements = vec![locked];
    let to = preset("square-12");
    let copy = reflow(&src, &to, &infos(&photos), Library::builtin());
    copy.album.check().unwrap();
    assert_eq!((copy.kept, copy.changed, copy.scaled), (0, 0, 1));
    let sx = to.spread().w / src.preset.spread().w;
    let Element::Photo(f) = &copy.album.spreads[1].elements[0] else {
        panic!("the locked frame stays");
    };
    assert!((f.rect.x - 100.0 * sx).abs() < 1e-9 && f.locked);
    assert!(
        copy.album.spreads[2].elements.is_empty(),
        "an empty spread stays empty"
    );
    assert_eq!(copy.album.next_id, src.next_id, "nothing new");
}

#[test]
fn the_cover_comes_along_with_each_part_in_its_place() {
    let photos = shoot(40);
    let mut src = album("square-12", "royal-heritage", &photos);
    let edit = crate::new_cover(&src);
    album_doc::apply(&mut src, &edit).unwrap();
    let was = src.cover_box().unwrap();
    let to = preset("square-8-press");
    let copy = reflow(&src, &to, &infos(&photos), Library::builtin()).album;
    copy.check().unwrap();
    let cover = copy.cover.as_ref().unwrap();
    // A press book: thin photo paper now, so a thinner spine.
    assert_eq!(cover.spec.paper, "photo-thin");
    let now = copy.cover_box().unwrap();
    assert_eq!(cover.laid, now);
    assert!(now.spine < was.spine && now.w() < was.w());
    let old = &src.cover.as_ref().unwrap().spread.elements;
    for (a, b) in old.iter().zip(&cover.spread.elements) {
        let (ra, rb) = (a.rect(), b.rect());
        let (ca, cb) = (ra.x + ra.w / 2.0, rb.x + rb.w / 2.0);
        assert_eq!(was.zone(ca), now.zone(cb), "each element stays on its part");
        assert!(rb.w < ra.w, "smaller on the smaller book");
        assert!(rb.y >= 0.0 && rb.y + rb.h <= now.h);
    }
}
