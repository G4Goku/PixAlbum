use album_catalog::{Measure, NewPhoto, PhotoWriter, Verdict, save_measures, save_verdicts};
use album_doc::{
    Edit, Fade, FadeEdge, FrameMask, NewAlbum, PhotoRef, apply as apply_edit, builtin_presets,
};

use super::*;

/// A page of the test album is about 305 mm wide and high; the fold is at its right edge.
const PAGE: f64 = 304.8;

/// Six 3:2 photos, 1 to 6; 4 and 5 are one burst.
fn catalog() -> Catalog {
    let mut catalog = Catalog::open_in_memory().unwrap();
    let tx = catalog.begin_write().unwrap();
    let mut writer = PhotoWriter::default();
    let ids: Vec<i64> = (1..=6)
        .map(|i| {
            let photo = NewPhoto {
                folder: "D:/Shoot".into(),
                name: format!("IMG_{i}.jpg"),
                fp: format!("fp{i}"),
                format: "jpeg".into(),
                width: 6000,
                height: 4000,
                orientation: 1,
                ..NewPhoto::default()
            };
            writer.insert(&tx, &photo).unwrap().unwrap()
        })
        .collect();
    let measures: Vec<_> = ids.iter().map(|&id| (id, Measure::default())).collect();
    save_measures(&tx, 1, &measures).unwrap();
    let verdicts: Vec<_> = ids
        .iter()
        .map(|&id| {
            let verdict = Verdict {
                score: Some(80),
                issues: 0,
                group: (id == 4 || id == 5).then_some(4),
            };
            (id, verdict)
        })
        .collect();
    save_verdicts(&tx, &verdicts).unwrap();
    tx.commit().unwrap();
    catalog
}

fn frame(id: u32, x: f64, y: f64, w: f64, h: f64) -> PhotoFrame {
    let mut f = PhotoFrame::new(0, Rect { x, y, w, h });
    f.photo = Some(PhotoRef {
        id,
        fp: format!("fp{id}"),
    });
    f
}

/// An album with these frames on its spreads.
fn album(spreads: &[Vec<PhotoFrame>]) -> Album {
    let spec = NewAlbum {
        name: "Test".into(),
        event: "other".into(),
        style: "editorial".into(),
        preset: builtin_presets()
            .iter()
            .find(|p| p.id == "square-12")
            .unwrap()
            .clone(),
        spreads: spreads.len() as u32,
    };
    let mut album = Album::new("a1".into(), spec, 0.0).unwrap();
    for (i, frames) in spreads.iter().enumerate() {
        let spread = album.spreads[i].id;
        let elements = frames.iter().cloned().map(Element::Photo).collect();
        apply_edit(&mut album, &Edit::AddElements { spread, elements }).unwrap();
    }
    album
}

fn check(album: &Album) -> AlbumNotes {
    check_album(&catalog(), album).unwrap()
}

#[test]
fn a_clean_album_has_no_notes() {
    let a = album(&[
        vec![
            frame(1, 20.0, 20.0, 150.0, 100.0),
            frame(2, 330.0, 20.0, 150.0, 100.0),
        ],
        // One photo filling each page, meeting on the fold.
        vec![
            frame(3, 0.0, 0.0, PAGE, 220.0),
            frame(4, PAGE, 0.0, PAGE, 220.0),
        ],
        vec![],
    ]);
    assert_eq!(check(&a), AlbumNotes::default());
}

#[test]
fn photos_over_the_fold_are_named_and_backgrounds_too() {
    let mut a = album(&[
        vec![frame(1, 250.0, 20.0, 150.0, 100.0)],
        vec![],
        vec![frame(3, 250.0, 20.0, 150.0, 100.0)],
    ]);
    a.spreads[1].background = Background::Image {
        photo: PhotoRef {
            id: 2,
            fp: "fp2".into(),
        },
        crop: Crop::default(),
        opacity: 0.4,
        color: "#ffffff".into(),
    };
    let Element::Photo(hidden) = &mut a.spreads[2].elements[0] else {
        panic!()
    };
    hidden.hidden = true;
    let found = check(&a);
    assert_eq!(found.spreads[&0], [SpreadNote::Fold { photo: 1 }]);
    assert!(found.spreads[&1].contains(&SpreadNote::Fold { photo: 2 }));
    assert!(!found.spreads.contains_key(&2), "hidden");
}

#[test]
fn hard_crops_say_how_much_is_left() {
    let mut close = frame(2, 330.0, 20.0, 150.0, 100.0);
    close.crop.zoom = 2.0;
    let a = album(&[vec![frame(1, 20.0, 20.0, 50.0, 200.0), close]]);
    let notes = &check(&a).spreads[&0];
    let share = |id: u32| {
        notes.iter().find_map(|n| match n {
            SpreadNote::Crop { photo, shown } if *photo == id => Some((shown * 100.0).round()),
            _ => None,
        })
    };
    assert_eq!((share(1), share(2)), (Some(17.0), Some(25.0)));
}

#[test]
fn repeats_name_where_the_first_one_is() {
    let one = |id| vec![frame(id, 20.0, 20.0, 150.0, 100.0)];
    let a = album(&[one(1), one(4), one(1), one(5)]);
    let found = check(&a).spreads;
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[&2], [SpreadNote::Again { photo: 1, on: 0 }]);
    let burst = SpreadNote::Burst {
        photo: 5,
        other: 4,
        on: 1,
    };
    assert_eq!(found[&3], [burst]);
}

#[test]
fn a_layout_used_again_soon_is_noticed() {
    let two = |a, b| {
        vec![
            frame(a, 20.0, 20.0, 150.0, 100.0),
            frame(b, 330.0, 20.0, 150.0, 100.0),
        ]
    };
    let mut a = album(&[two(1, 2), vec![], two(3, 6)]);
    for i in [0, 1, 2] {
        a.spreads[i].template = Some("s2-S-S".into());
    }
    let found = check(&a).spreads;
    assert_eq!(found.len(), 1, "an empty spread does not count: {found:?}");
    assert_eq!(found[&2], [SpreadNote::SameLayout { on: 0 }]);
}

#[test]
fn sharp_on_sharp_is_told_from_photos_on_a_background() {
    let small = || frame(2, 60.0, 60.0, 90.0, 60.0);
    let under = |f: PhotoFrame| vec![f, small()];
    let framed = frame(1, 20.0, 20.0, 180.0, 120.0);
    let mut pale = framed.clone();
    pale.opacity = 0.4;
    let mut faded = framed.clone();
    faded.mask = Some(FrameMask {
        fade: Some(Fade {
            edge: FadeEdge::Left,
            size: 0.4,
        }),
        ..FrameMask::default()
    });
    let page = frame(1, 0.0, 0.0, PAGE, PAGE);
    let beside = frame(1, 151.0, 60.0, 90.0, 60.0);
    for (what, frames, hit) in [
        ("framed", under(framed), true),
        ("pale", under(pale), false),
        ("faded", under(faded), false),
        ("a full page", under(page), false),
        ("beside", under(beside), false),
    ] {
        let found = check(&album(&[frames])).overlaps;
        assert_eq!(!found.is_empty(), hit, "{what}");
    }
}
