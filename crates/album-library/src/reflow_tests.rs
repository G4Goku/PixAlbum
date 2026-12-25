use album_catalog::{NewPhoto, PhotoWriter};
use album_doc::{NewAlbum, builtin_presets};

use super::*;
use crate::{BuildRequest, plan_build};

const MIN: i64 = 60 * 1000;

fn preset(id: &str) -> Preset {
    builtin_presets()
        .iter()
        .find(|p| p.id == id)
        .unwrap()
        .clone()
}

/// 40 photos over two events, every fourth a portrait, all picked.
fn catalog() -> Catalog {
    let mut catalog = Catalog::open_in_memory().unwrap();
    let tx = catalog.begin_write().unwrap();
    let mut writer = PhotoWriter::default();
    for i in 0..40i64 {
        let start = if i < 20 { 0 } else { 120 * MIN };
        let (width, height) = if i % 4 == 0 {
            (4000, 6000)
        } else {
            (6000, 4000)
        };
        let photo = NewPhoto {
            folder: "D:/Shoot".into(),
            name: format!("IMG_{i:02}.jpg"),
            fp: format!("fp{i}"),
            format: "jpeg".into(),
            width,
            height,
            orientation: 1,
            captured_ms: Some(1_800_000_000_000 + start + i * MIN),
            flag: 1,
            ..NewPhoto::default()
        };
        writer.insert(&tx, &photo).unwrap().unwrap();
    }
    tx.commit().unwrap();
    catalog
}

fn built(catalog: &Catalog) -> Album {
    let spec = NewAlbum {
        name: "Anu & Rahul".into(),
        event: "wedding-kerala".into(),
        style: "royal-heritage".into(),
        preset: preset("square-12"),
        spreads: 1,
    };
    let base = Album::new("a1".into(), spec, 0.0).unwrap();
    plan_build(catalog, &base, &BuildRequest::default())
        .unwrap()
        .build
        .album
}

fn placed(album: &Album) -> Vec<u32> {
    let mut ids: Vec<u32> = album
        .spreads
        .iter()
        .flat_map(|s| &s.elements)
        .filter_map(|e| match e {
            Element::Photo(f) => f.photo.as_ref().map(|p| p.id),
            _ => None,
        })
        .collect();
    ids.sort_unstable();
    ids
}

#[test]
fn a_copy_at_another_size_keeps_the_photos_and_says_what_changed() {
    let catalog = catalog();
    let album = built(&catalog);
    let to = preset("sheet-12x36");
    let (copy, s) = reflow_album(&catalog, &album, &to, None, &[]).unwrap();
    copy.check().unwrap();
    assert_eq!(copy.name, format!("Anu & Rahul, {}", to.name));
    assert_eq!(copy.preset, to);
    assert_eq!(placed(&copy), placed(&album));
    assert_eq!(s.spreads, album.spreads.len());
    assert_eq!(s.kept + s.changed + s.scaled, album.spreads.len());
    assert_eq!(s.scaled, 0);

    let (named, _) = reflow_album(&catalog, &album, &to, Some("  Parents' book "), &[]).unwrap();
    assert_eq!(named.name, "Parents' book");
    let (blank, _) = reflow_album(&catalog, &album, &to, Some(" "), &[]).unwrap();
    assert_eq!(blank.name, copy_name(&album, &to));
}

#[test]
fn the_albums_own_size_is_refused() {
    let catalog = catalog();
    let album = built(&catalog);
    let why = reflow_album(&catalog, &album, &album.preset, None, &[]).unwrap_err();
    assert!(why.to_string().contains("choose another size"), "{why}");
}
