use album_catalog::{NewPhoto, PhotoWriter};
use album_doc::{
    Element, NewAlbum, PhotoFrame, PhotoRef, TextBox, apply as apply_edit, builtin_presets,
};

use super::*;
use crate::SavedLayouts;

/// A catalog with two landscape photos and one turned portrait. Returns their ids.
pub(crate) fn catalog() -> (Catalog, Vec<u32>) {
    let mut catalog = Catalog::open_in_memory().unwrap();
    let tx = catalog.begin_write().unwrap();
    let mut writer = PhotoWriter::default();
    let ids = (0..3)
        .map(|i| {
            let photo = NewPhoto {
                folder: "D:/Shoot".into(),
                name: format!("IMG_{i}.jpg"),
                fp: format!("fp{i}"),
                format: "jpeg".into(),
                width: 6000,
                height: 4000,
                orientation: if i == 2 { 6 } else { 1 },
                ..NewPhoto::default()
            };
            writer.insert(&tx, &photo).unwrap().unwrap() as u32
        })
        .collect();
    tx.commit().unwrap();
    (catalog, ids)
}

fn rect(x: f64) -> album_doc::Rect {
    album_doc::Rect {
        x,
        y: 20.0,
        w: 100.0,
        h: 80.0,
    }
}

/// Two spreads; the second holds a frame for each photo under a title.
pub(crate) fn album(ids: &[u32]) -> Album {
    let spec = NewAlbum {
        name: "Anu & Rahul".into(),
        event: "wedding-kerala".into(),
        style: "editorial".into(),
        preset: builtin_presets()
            .iter()
            .find(|p| p.id == "square-12")
            .unwrap()
            .clone(),
        spreads: 2,
    };
    let mut album = Album::new("a1".into(), spec, 0.0).unwrap();
    let mut elements: Vec<Element> = ids
        .iter()
        .enumerate()
        .map(|(i, &id)| {
            let mut f = PhotoFrame::new(0, rect(120.0 * i as f64));
            f.photo = Some(PhotoRef {
                id,
                fp: format!("fp{i}"),
            });
            Element::Photo(f)
        })
        .collect();
    elements.push(Element::Text(TextBox::new(
        0,
        rect(400.0),
        "Anu & Rahul",
        "Lora",
        18.0,
    )));
    let spread = album.spreads[1].id;
    apply_edit(&mut album, &Edit::AddElements { spread, elements }).unwrap();
    album
}

#[test]
fn suggestions_hold_the_spreads_photos() {
    let (catalog, ids) = catalog();
    let album = album(&ids);
    let spread = album.spreads[1].id;
    let all = suggest(&catalog, &album, spread, &[], None).unwrap();
    assert!(!all.is_empty() && all.len() <= MAX_SUGGESTIONS);
    assert!(all.windows(2).all(|w| w[0].score >= w[1].score));
    for s in &all {
        let mut placed: Vec<u32> = s.frames.iter().filter_map(|f| f.photo).collect();
        placed.sort_unstable();
        assert_eq!(placed, ids, "{}: every photo once", s.id);
        assert!(
            s.frames
                .iter()
                .all(|f| f.image[2] >= 1.0 - 1e-9 && f.image[3] >= 1.0 - 1e-9)
        );
    }
    let err = suggest(&catalog, &album, 9999, &[], None).unwrap_err();
    assert!(matches!(err, LibraryError::NotFound(_)));
}

#[test]
fn applying_is_one_step_that_undoes_exactly() {
    let (catalog, ids) = catalog();
    let start = album(&ids);
    let spread = start.spreads[1].id;
    let best = suggest(&catalog, &start, spread, &[], None).unwrap()[0]
        .id
        .clone();
    let edit = apply(&catalog, &start, spread, &best, &[], None, None).unwrap();
    let mut a = start.clone();
    let applied = apply_edit(&mut a, &edit).unwrap().expect("a change");
    a.check().unwrap();
    let s = &a.spreads[1];
    assert_eq!(s.template.as_deref(), Some(best.as_str()));
    assert_eq!(s.elements.len(), 4);
    assert!(
        matches!(s.elements[3], Element::Text(_)),
        "the title stays on top"
    );
    for e in &applied.undo {
        apply_edit(&mut a, e).unwrap();
    }
    assert_eq!(a.spreads, start.spreads);
    let err = apply(&catalog, &start, spread, "no-such-layout", &[], None, None).unwrap_err();
    assert!(err.to_string().contains("does not fit"), "{err}");
}

#[test]
fn an_empty_spread_lays_out_the_frames_asked_for() {
    let (catalog, _) = catalog();
    let start = album(&[]);
    let spread = start.spreads[0].id;
    assert!(
        suggest(&catalog, &start, spread, &[], None)
            .unwrap()
            .is_empty()
    );
    assert!(apply(&catalog, &start, spread, "s4-cols-cols", &[], None, None).is_err());
    let four = suggest(&catalog, &start, spread, &[], Some(4)).unwrap();
    assert!(
        four.iter()
            .all(|s| s.frames.len() == 4 && s.frames.iter().all(|f| f.photo.is_none()))
    );
    let words: Vec<&str> = four.iter().filter_map(|s| s.reason.as_deref()).collect();
    assert!(
        words
            .iter()
            .all(|w| !w.contains("crop") && !w.contains("PPI")),
        "empty frames have no photos to crop: {words:?}"
    );
    let edit = apply(&catalog, &start, spread, &four[0].id, &[], Some(4), None).unwrap();
    let mut a = start.clone();
    apply_edit(&mut a, &edit).unwrap();
    let frames = a.spreads[0]
        .elements
        .iter()
        .filter(|e| matches!(e, Element::Photo(_)))
        .count();
    assert_eq!(frames, 4);
}

#[test]
fn saved_layouts_are_kept_offered_and_removed() {
    let (catalog, ids) = catalog();
    let album = album(&ids);
    let spread = album.spreads[1].id;
    let dir = tempfile::tempdir().unwrap();
    let store = SavedLayouts::new(dir.path().join("layouts.json"));
    assert!(store.list().is_empty(), "no file, no layouts");
    let first = store.save(spread_layout(&album, spread).unwrap()).unwrap();
    let second = store.save(spread_layout(&album, spread).unwrap()).unwrap();
    assert_eq!(
        (first.id.as_str(), second.id.as_str()),
        ("saved-1", "saved-2")
    );
    let saved = store.list();
    let offered = suggest(&catalog, &album, spread, &saved, None).unwrap();
    assert!(offered.iter().any(|s| s.id == "saved-1" && s.saved));
    store.remove("saved-1").unwrap();
    assert!(matches!(
        store.remove("saved-1"),
        Err(LibraryError::NotFound(_))
    ));
    assert_eq!(store.list().len(), 1);
    assert_eq!(
        store
            .save(spread_layout(&album, spread).unwrap())
            .unwrap()
            .id,
        "saved-3"
    );
    std::fs::write(dir.path().join("layouts.json"), "{ not json").unwrap();
    assert!(store.list().is_empty(), "an unreadable file gives none");
    assert!(
        spread_layout(&album, album.spreads[0].id).is_err(),
        "no frames to save"
    );
}
