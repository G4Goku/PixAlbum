//! The album file format: the current output must match the committed fixture of this schema
//! version (so a format change is always deliberate), and every older fixture must still load.
//! After a deliberate change, run once with `PIXALBUM_UPDATE_FIXTURES=1` and review the diff.

use std::path::{Path, PathBuf};

use album_doc::{
    Album, Background, DocError, Element, NewAlbum, PhotoFrame, PhotoRef, Rect, SCHEMA_VERSION,
    Shape, ShapeKind, Stroke, TextAlign, TextBox, album_from_json, album_to_json, builtin_presets,
};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
}

/// A small album that uses every kind of element.
fn sample() -> Album {
    let preset = builtin_presets()
        .iter()
        .find(|p| p.id == "square-12")
        .unwrap()
        .clone();
    let spec = NewAlbum {
        name: "Anu & Rahul".into(),
        event: "wedding-kerala".into(),
        style: "royal-heritage".into(),
        preset,
        spreads: 2,
    };
    let mut album = Album::new("a1b2c3d4".into(), spec, 1_798_000_000_000.0).unwrap();
    let ids = [album.take_id(), album.take_id(), album.take_id()];
    let first = &mut album.spreads[0];
    first.background = Background::Color {
        color: "#F7F1EB".into(),
    };
    first.template = Some("s3-hero-left".into());
    first.chapter = Some("ceremony".into());
    first.elements = vec![
        Element::Photo(PhotoFrame {
            id: ids[0],
            rect: Rect {
                x: 20.0,
                y: 20.0,
                w: 264.8,
                h: 264.8,
            },
            rotation: 0.0,
            photo: Some(PhotoRef {
                id: 412,
                fp: "2f9c0e7a41b3d5e8".into(),
            }),
            crop: album_doc::Crop {
                cx: 0.5,
                cy: 0.4,
                zoom: 1.2,
            },
            border: Some(Stroke {
                width_mm: 0.6,
                color: "#C9A24A".into(),
            }),
            radius_mm: 0.0,
            opacity: 1.0,
        }),
        Element::Text(TextBox {
            id: ids[1],
            rect: Rect {
                x: 330.0,
                y: 250.0,
                w: 250.0,
                h: 20.0,
            },
            rotation: 0.0,
            text: "ഒരുമിച്ച് · Together".into(),
            font: "Noto Serif Malayalam".into(),
            size_pt: 14.0,
            color: "#151417".into(),
            align: TextAlign::Center,
        }),
        Element::Shape(Shape {
            id: ids[2],
            rect: Rect {
                x: 330.0,
                y: 240.0,
                w: 250.0,
                h: 0.0,
            },
            rotation: 0.0,
            shape: ShapeKind::Line,
            fill: None,
            stroke: Some(Stroke {
                width_mm: 0.3,
                color: "#C9A24A".into(),
            }),
        }),
    ];
    album.revision = 7;
    album
}

#[test]
fn current_format_matches_its_fixture() {
    let file = fixtures().join(format!("album-v{SCHEMA_VERSION}.json"));
    let json = album_to_json(&sample());
    if std::env::var_os("PIXALBUM_UPDATE_FIXTURES").is_some() {
        std::fs::write(&file, &json).unwrap();
    }
    let committed = std::fs::read_to_string(&file)
        .unwrap_or_else(|_| panic!("{} exists", file.display()))
        .replace("\r\n", "\n");
    assert_eq!(
        String::from_utf8(json).unwrap(),
        committed,
        "the album format changed: bump SCHEMA_VERSION with a migration, or update the fixture"
    );
}

#[test]
fn every_fixture_loads_into_the_current_model() {
    let mut seen = 0;
    for entry in std::fs::read_dir(fixtures()).unwrap() {
        let path = entry.unwrap().path();
        let bytes = std::fs::read(&path).unwrap();
        let album = album_from_json(&bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(album.schema, SCHEMA_VERSION);
        seen += 1;
    }
    assert!(seen >= 1);
}

#[test]
fn round_trip_is_lossless() {
    let album = sample();
    assert_eq!(album_from_json(&album_to_json(&album)).unwrap(), album);
}

#[test]
fn newer_formats_are_refused_with_a_clear_message() {
    let mut value: serde_json::Value = serde_json::from_slice(&album_to_json(&sample())).unwrap();
    value["schema"] = (SCHEMA_VERSION + 1).into();
    let err = album_from_json(&serde_json::to_vec(&value).unwrap()).unwrap_err();
    assert!(matches!(err, DocError::TooNew { .. }));
    assert!(err.to_string().contains("newer PixAlbum"));
}

#[test]
fn damaged_files_are_reported_as_damaged() {
    let good = album_to_json(&sample());
    let truncated = &good[..good.len() / 2];
    let cases: Vec<Vec<u8>> = vec![
        truncated.to_vec(),
        b"{}".to_vec(),
        br#"{"schema": 0}"#.to_vec(),
        String::from_utf8(good.clone())
            .unwrap()
            .replace("\"nextId\": 6", "\"nextId\": 2")
            .into_bytes(),
    ];
    for bytes in cases {
        let err = album_from_json(&bytes).unwrap_err();
        assert!(matches!(err, DocError::Damaged(_)), "{err}");
    }
}
