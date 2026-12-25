use super::*;
use crate::test_photos::seeded;

fn names(conn: &Connection, ids: &[u32]) -> Vec<String> {
    ids.iter()
        .map(|id| {
            conn.query_row("SELECT name FROM photos WHERE id = ?", [id], |r| r.get(0))
                .unwrap()
        })
        .collect()
}

#[test]
fn finds_fingerprints_by_id() {
    let catalog = seeded();
    let list = list_photos(catalog.conn(), "", PhotoSort::Name, false).unwrap();
    let first = list.ids[0];
    let found = fingerprints(catalog.conn(), &[first, 9999]).unwrap();
    assert_eq!(found.len(), 1, "an unknown id is left out");
    assert!(!found[&first].is_empty());
}

#[test]
fn layout_photos_are_upright_with_stars_and_picks() {
    let catalog = seeded();
    let list = list_photos(catalog.conn(), "", PhotoSort::Name, false).unwrap();
    let ids = names(catalog.conn(), &list.ids);
    let id = |name: &str| list.ids[ids.iter().position(|n| n == name).unwrap()];
    let found = layout_photos(
        catalog.conn(),
        &[id("IMG_0401.jpg"), id("IMG_0402.jpg"), 9999],
    )
    .unwrap();
    assert_eq!(found.len(), 2, "an unknown id is left out");
    let first = found[&id("IMG_0401.jpg")];
    assert_eq!(
        (first.width, first.height, first.rating, first.pick),
        (6000, 4000, 5, true)
    );
    let turned = found[&id("IMG_0402.jpg")];
    assert_eq!(
        (turned.width, turned.height, turned.pick),
        (4000, 6000, false)
    );
}

#[test]
fn lists_in_columns_with_upright_aspect() {
    let catalog = seeded();
    let list = list_photos(catalog.conn(), "", PhotoSort::Time, false).unwrap();
    assert_eq!(
        names(catalog.conn(), &list.ids),
        [
            "IMG_0401.jpg",
            "IMG_0402.jpg",
            "DSC_1000.jpg",
            "DSC_1001.jpg"
        ],
        "by time, photos without a time last"
    );
    // Landscape 6000×4000, the same turned upright (orientation 6), then unknown size.
    assert_eq!(list.aspect, [1500, 666, 1500, 1500]);
    assert_eq!(list.rating, [5, 3, 0, 1]);
    assert_eq!(list.flag, [1, 0, -1, 0]);
    assert_eq!(list.label, [1, 3, 0, 0]);
    assert_eq!(list.state, [0, 0, 0, 0]);
    assert_eq!(names(catalog.conn(), &list.missing), ["DSC_1001.jpg"]);
}

#[test]
fn lists_the_photo_checks_and_sorts_by_score() {
    let catalog = crate::test_photos::checked();
    let conn = catalog.conn();
    let list = list_photos(conn, "", PhotoSort::Score, true).unwrap();
    assert_eq!(
        names(conn, &list.ids),
        [
            "IMG_0401.jpg",
            "IMG_0402.jpg",
            "DSC_1000.jpg",
            "DSC_1001.jpg"
        ]
    );
    assert_eq!(list.score, [88, 40, 30, NOT_CHECKED]);
    assert_eq!(list.issues, [0, 17, 2, 0]);
    assert_eq!(list.group, [list.ids[0], list.ids[0], 0, 0]);
    // Lowest first, and the unchecked photo still last.
    let up = list_photos(conn, "", PhotoSort::Score, false).unwrap();
    assert_eq!(
        names(conn, &up.ids),
        [
            "DSC_1000.jpg",
            "IMG_0402.jpg",
            "IMG_0401.jpg",
            "DSC_1001.jpg"
        ]
    );
}

#[test]
fn details_carry_the_checks_and_the_better_shot() {
    let catalog = crate::test_photos::checked();
    let conn = catalog.conn();
    let list = list_photos(conn, "", PhotoSort::Score, true).unwrap();
    let info = |i: usize| photo_info(conn, list.ids[i]).unwrap().unwrap();
    let best = info(0);
    assert_eq!((best.score, best.issues, best.best), (Some(88), 0, None));
    let extra = info(1);
    assert_eq!(extra.score, Some(40));
    assert_eq!(extra.issues, 17);
    assert_eq!(extra.best.as_deref(), Some("IMG_0401.jpg"));
    let unchecked = info(3);
    assert_eq!(
        (unchecked.score, unchecked.issues, unchecked.best),
        (None, 0, None)
    );
}

#[test]
fn sorts_every_way_and_filters() {
    let catalog = seeded();
    let conn = catalog.conn();
    let order = |filter: &str, sort, descending| {
        names(
            conn,
            &list_photos(conn, filter, sort, descending).unwrap().ids,
        )
    };
    assert_eq!(
        order("", PhotoSort::Time, true),
        [
            "DSC_1000.jpg",
            "IMG_0402.jpg",
            "IMG_0401.jpg",
            "DSC_1001.jpg"
        ],
        "newest first, still no time last"
    );
    assert_eq!(
        order("", PhotoSort::Name, false),
        [
            "DSC_1000.jpg",
            "DSC_1001.jpg",
            "IMG_0401.jpg",
            "IMG_0402.jpg"
        ]
    );
    assert_eq!(
        order("", PhotoSort::Rating, true),
        [
            "IMG_0401.jpg",
            "IMG_0402.jpg",
            "DSC_1001.jpg",
            "DSC_1000.jpg"
        ]
    );
    assert_eq!(
        order("", PhotoSort::Imported, true),
        [
            "DSC_1001.jpg",
            "DSC_1000.jpg",
            "IMG_0402.jpg",
            "IMG_0401.jpg"
        ]
    );
    assert_eq!(
        order("rating>=3", PhotoSort::Name, true),
        ["IMG_0402.jpg", "IMG_0401.jpg"]
    );
}

#[test]
fn bad_filters_are_errors() {
    let catalog = seeded();
    let err = list_photos(catalog.conn(), "rating>>3", PhotoSort::Time, false).unwrap_err();
    assert!(matches!(err, CatalogError::Filter(_)), "{err}");
    let core: album_core::Error = err.into();
    assert_eq!(core.code(), album_core::ErrorCode::InvalidInput);
}

#[test]
fn photo_details() {
    let catalog = seeded();
    let conn = catalog.conn();
    let list = list_photos(conn, "", PhotoSort::Time, false).unwrap();
    let first = photo_info(conn, list.ids[0]).unwrap().unwrap();
    assert_eq!(first.name, "IMG_0401.jpg");
    assert_eq!(first.folder, "D:/Shoots/Wedding");
    assert_eq!((first.width, first.height), (6000, 4000));
    assert_eq!(first.taken.as_deref(), Some("2026-12-20 16:30:00"));
    assert_eq!(first.camera.as_deref(), Some("Nikon Z 6"));
    assert_eq!(first.lens.as_deref(), Some("50mm f/1.8"));
    assert_eq!(
        (first.iso, first.aperture, first.focal),
        (Some(400), Some(1.8), Some(50.0))
    );
    assert_eq!((first.rating, first.flag), (5, 1));
    assert_eq!(first.label.as_deref(), Some("red"));
    assert_eq!(first.keywords, ["Bride"]);
    assert!(!first.missing);

    let portrait = photo_info(conn, list.ids[1]).unwrap().unwrap();
    assert_eq!((portrait.width, portrait.height), (4000, 6000));

    let last = photo_info(conn, list.ids[3]).unwrap().unwrap();
    assert_eq!((last.taken, last.camera), (None, None));
    assert!(last.missing);

    assert_eq!(photo_info(conn, 9999).unwrap(), None);
}

#[test]
fn camera_names_read_naturally() {
    assert_eq!(
        camera_name(Some("Canon"), Some("Canon EOS R6")).as_deref(),
        Some("Canon EOS R6")
    );
    assert_eq!(
        camera_name(Some("NIKON CORPORATION"), Some("NIKON Z 6")).as_deref(),
        Some("NIKON Z 6")
    );
    assert_eq!(camera_name(Some("Sony"), None).as_deref(), Some("Sony"));
    assert_eq!(
        camera_name(Some(" "), Some("X100V")).as_deref(),
        Some("X100V")
    );
    assert_eq!(camera_name(None, None), None);
}

#[test]
fn build_photos_pass_the_filter_by_time_and_upright() {
    let catalog = seeded();
    let all = build_photos(catalog.conn(), "").unwrap();
    let names_all = names(
        catalog.conn(),
        &all.iter().map(|r| r.id).collect::<Vec<_>>(),
    );
    assert_eq!(
        names_all,
        [
            "IMG_0401.jpg",
            "IMG_0402.jpg",
            "DSC_1000.jpg",
            "DSC_1001.jpg"
        ],
        "by time, untimed last"
    );
    assert!(all[0].pick && all[0].rating == 5 && all[0].taken_ms.is_some());
    assert_eq!(
        (all[1].width, all[1].height),
        (4000, 6000),
        "turned upright"
    );
    assert!(all.iter().all(|r| !r.fp.is_empty()));
    assert!(all.last().unwrap().taken_ms.is_none());
    let picks = build_photos(catalog.conn(), "flag:pick").unwrap();
    assert_eq!(picks.len(), 1);
    assert_eq!(picks[0].id, all[0].id);
    assert!(build_photos(catalog.conn(), "rating>=").is_err());
    assert!(all.iter().all(|r| r.keep.is_none() && r.burst.is_none()));
}

#[test]
fn build_photos_carry_the_keep_score_and_the_burst() {
    let catalog = crate::test_photos::checked();
    let all = build_photos(catalog.conn(), "").unwrap();
    let got: Vec<(Option<u8>, Option<u32>)> = all.iter().map(|r| (r.keep, r.burst)).collect();
    let best = Some(all[0].id);
    assert_eq!(
        got,
        [
            (Some(88), best),
            (Some(40), best),
            (Some(30), None),
            (None, None)
        ],
        "IMG_0401 leads the burst, IMG_0402 is its extra shot, DSC_1001 is not checked"
    );
}
