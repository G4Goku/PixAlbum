//! A small catalog for filter and query tests.

use crate::civil::{DAY_MS, days_from_civil};
use crate::{
    Camera, Catalog, Measure, NewPhoto, PhotoWriter, Verdict, save_measures, save_verdicts,
};

pub(crate) fn at(year: i64, month: u32, day: u32, hour: i64, minute: i64) -> i64 {
    days_from_civil(year, month, day) * DAY_MS + (hour * 60 + minute) * 60_000
}

fn camera(make: &str, model: &str) -> Option<Camera> {
    Some(Camera {
        make: Some(make.into()),
        model: Some(model.into()),
        serial: None,
    })
}

/// Four photos:
/// - IMG_0401: 5 stars, pick, red, Nikon Z 6, 2026-12-20 16:30, keyword Bride
/// - IMG_0402: 3 stars, green, Nikon Z 6, 2026-12-20 18:45, portrait (orientation 6), Family
/// - DSC_1000: reject, Canon EOS R6, 2026-12-21 00:30
/// - DSC_1001: 1 star, no camera, no time, size unknown, missing
pub(crate) fn seeded() -> Catalog {
    let base = NewPhoto {
        folder: "D:/Shoots/Wedding".into(),
        size: 1000,
        mtime_ms: 1,
        format: "jpeg".into(),
        width: 6000,
        height: 4000,
        orientation: 1,
        imported_ms: 2,
        ..NewPhoto::default()
    };
    let photos = [
        NewPhoto {
            name: "IMG_0401.jpg".into(),
            fp: "a1".into(),
            rating: 5,
            flag: 1,
            label: Some("red".into()),
            camera: camera("Nikon", "Z 6"),
            captured_ms: Some(at(2026, 12, 20, 16, 30)),
            keywords: vec!["Bride".into()],
            lens: Some("50mm f/1.8".into()),
            iso: Some(400),
            shutter: Some("1/250".into()),
            aperture: Some(1.8),
            focal: Some(50.0),
            ..base.clone()
        },
        NewPhoto {
            name: "IMG_0402.jpg".into(),
            fp: "a2".into(),
            rating: 3,
            label: Some("green".into()),
            camera: camera("Nikon", "Z 6"),
            captured_ms: Some(at(2026, 12, 20, 18, 45)),
            orientation: 6,
            keywords: vec!["Family".into()],
            ..base.clone()
        },
        NewPhoto {
            name: "DSC_1000.jpg".into(),
            fp: "a3".into(),
            flag: -1,
            camera: camera("Canon", "EOS R6"),
            captured_ms: Some(at(2026, 12, 21, 0, 30)),
            ..base.clone()
        },
        NewPhoto {
            name: "DSC_1001.jpg".into(),
            fp: "a4".into(),
            rating: 1,
            width: 0,
            height: 0,
            ..base
        },
    ];
    let mut catalog = Catalog::open_in_memory().unwrap();
    let tx = catalog.begin_write().unwrap();
    let mut writer = PhotoWriter::default();
    for p in &photos {
        writer.insert(&tx, p).unwrap();
    }
    tx.commit().unwrap();
    catalog
        .conn()
        .execute(
            "UPDATE photos SET missing = 1 WHERE name = 'DSC_1001.jpg'",
            [],
        )
        .unwrap();
    catalog
}

/// The seeded catalog with photo checks:
/// - IMG_0401: score 88, clean, the best of a burst with IMG_0402
/// - IMG_0402: score 40, soft, an extra shot of that burst
/// - DSC_1000: score 30, dark
/// - DSC_1001: not checked
pub(crate) fn checked() -> Catalog {
    let catalog = seeded();
    let conn = catalog.conn();
    let id = |name: &str| -> i64 {
        conn.query_row("SELECT id FROM photos WHERE name = ?1", [name], |r| {
            r.get(0)
        })
        .unwrap()
    };
    let (a, b, c) = (id("IMG_0401.jpg"), id("IMG_0402.jpg"), id("DSC_1000.jpg"));
    let m = Measure::default();
    save_measures(conn, 1, &[(a, m), (b, m), (c, m)]).unwrap();
    let verdict = |score, issues, group| Verdict {
        score: Some(score),
        issues,
        group,
    };
    save_verdicts(
        conn,
        &[
            (a, verdict(88, 0, Some(a))),
            (b, verdict(40, 1 | 16, Some(a))),
            (c, verdict(30, 2, None)),
        ],
    )
    .unwrap();
    catalog
}
