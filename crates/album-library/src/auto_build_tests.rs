use album_catalog::{NewPhoto, PhotoWriter};
use album_doc::{AlbumSession, History, NewAlbum, builtin_presets};

use super::*;

const MIN: i64 = 60 * 1000;

/// 30 photos in two events two hours apart: every fifth is picked, every seventh rejected (none
/// both), stars 0–5 in turn; photo 3 is a 3-star portrait. Returns their ids in time order.
fn catalog() -> (Catalog, Vec<u32>) {
    let mut catalog = Catalog::open_in_memory().unwrap();
    let tx = catalog.begin_write().unwrap();
    let mut writer = PhotoWriter::default();
    let ids = (0..30i64)
        .map(|i| {
            let start = if i < 15 { 0 } else { 120 * MIN };
            let photo = NewPhoto {
                folder: "D:/Shoot".into(),
                name: format!("IMG_{i:02}.jpg"),
                fp: format!("fp{i}"),
                format: "jpeg".into(),
                width: 6000,
                height: 4000,
                orientation: if i == 3 { 6 } else { 1 },
                captured_ms: Some(1_800_000_000_000 + start + i * MIN),
                rating: (i % 6) as u8,
                flag: if i % 5 == 0 {
                    1
                } else if i % 7 == 0 {
                    -1
                } else {
                    0
                },
                ..NewPhoto::default()
            };
            writer.insert(&tx, &photo).unwrap().unwrap() as u32
        })
        .collect();
    tx.commit().unwrap();
    (catalog, ids)
}

fn album(spreads: u32) -> Album {
    let spec = NewAlbum {
        name: "Anu & Rahul".into(),
        event: "wedding-kerala".into(),
        style: "royal-heritage".into(),
        preset: builtin_presets()
            .iter()
            .find(|p| p.id == "square-12")
            .unwrap()
            .clone(),
        spreads,
    };
    Album::new("a1".into(), spec, 0.0).unwrap()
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

fn used(catalog: &Catalog, request: &BuildRequest) -> (Vec<u32>, BuildSummary) {
    let p = plan(catalog, &album(1), request).unwrap();
    let mut ids = placed(&p.build.album);
    ids.sort_unstable();
    (ids, p.summary)
}

#[test]
fn a_filter_chooses_the_photos_rejects_left_out() {
    let (catalog, ids) = catalog();
    let request = |f: &str| BuildRequest {
        photos: PhotoChoice::Matching(f.into()),
        ..BuildRequest::default()
    };
    // Ratings run 0-5 by i % 6; i % 5 == 0 is picked, else i % 7 == 0 rejected.
    let (got, s) = used(&catalog, &request("rating>=5 or flag:pick"));
    let want: Vec<u32> = (0..30)
        .filter(|i| (i % 6 == 5 || i % 5 == 0) && !(i % 7 == 0 && i % 5 != 0))
        .map(|i| ids[i])
        .collect();
    assert_eq!(got, want);
    assert!(!s.picks);

    let why = plan(&catalog, &album(1), &request("keyword:nobody")).unwrap_err();
    assert_eq!(
        why.to_string(),
        "No photos match \"keyword:nobody\" (rejects left out)."
    );
    let why = plan(&catalog, &album(1), &request("rating>>3")).unwrap_err();
    assert!(why.to_string().contains("Filter"), "{why}");
}

#[test]
fn auto_takes_the_picks_else_every_photo_not_rejected() {
    let (catalog, ids) = catalog();
    let (got, s) = used(&catalog, &BuildRequest::default());
    let picks: Vec<u32> = (0..30).step_by(5).map(|i| ids[i]).collect();
    assert_eq!(got, picks);
    assert!(s.picks);
    assert_eq!(s.photos, 6);
    assert_eq!(s.first_day.as_deref(), Some("15 January 2027"));

    catalog
        .conn()
        .execute("UPDATE photos SET flag = 0 WHERE flag = 1", [])
        .unwrap();
    let (got, s) = used(&catalog, &BuildRequest::default());
    let rejected = [ids[7], ids[14], ids[21], ids[28]];
    assert_eq!(got.len(), 26);
    assert!(
        rejected.iter().all(|r| !got.contains(r)),
        "rejects stay out"
    );
    assert!(!s.picks);
}

#[test]
fn stars_and_missing_files_narrow_the_choice() {
    let (catalog, ids) = catalog();
    catalog
        .conn()
        .execute("UPDATE photos SET missing = 1 WHERE id = ?", [ids[1]])
        .unwrap();
    let request = BuildRequest {
        photos: PhotoChoice::NotRejected,
        min_stars: 4,
        ..BuildRequest::default()
    };
    let (got, s) = used(&catalog, &request);
    let want: Vec<u32> = (0..30)
        .filter(|i| i % 6 >= 4 && !(i % 7 == 0 && i % 5 != 0) && *i != 1)
        .map(|i| ids[i])
        .collect();
    assert_eq!(got, want);
    assert!(!s.picks);

    // Picks 0, 5, 10, 15, 20 and 25 have 0, 5, 4, 3, 2 and 1 stars.
    let picks = |min_stars| BuildRequest {
        photos: PhotoChoice::Picks,
        min_stars,
        ..BuildRequest::default()
    };
    assert_eq!(used(&catalog, &picks(4)).0, [ids[5], ids[10]]);
    catalog
        .conn()
        .execute("UPDATE photos SET flag = 0 WHERE flag = 1", [])
        .unwrap();
    let err = plan(&catalog, &album(1), &picks(0))
        .unwrap_err()
        .to_string();
    assert!(err.starts_with("No picks match"), "{err}");
    catalog
        .conn()
        .execute("UPDATE photos SET rating = 2", [])
        .unwrap();
    let err = plan(
        &catalog,
        &album(1),
        &BuildRequest {
            min_stars: 3,
            ..BuildRequest::default()
        },
    )
    .unwrap_err()
    .to_string();
    assert!(err.starts_with("No photos have that many stars"), "{err}");
}

#[test]
fn a_blueprint_names_the_chapters_and_the_title_opens_the_album() {
    let (catalog, _) = catalog();
    let request = BuildRequest {
        photos: PhotoChoice::NotRejected,
        blueprint: Some("kerala-hindu-wedding".into()),
        title: " Anu & Rahul ".into(),
        subtitle: "15 January 2027".into(),
        seed: 3,
        ..BuildRequest::default()
    };
    let p = plan(&catalog, &album(1), &request).unwrap();
    assert_eq!(p.build.album.spreads[0].template.as_deref(), Some("title"));
    assert_eq!(p.summary.chapters[0].name, "Getting ready");
    assert_eq!(p.summary.chapters.last().unwrap().name, "Reception");
    assert_eq!(p.summary.spreads, p.build.album.spreads.len());
    let unknown = BuildRequest {
        blueprint: Some("nope".into()),
        ..request
    };
    assert!(matches!(
        plan(&catalog, &album(1), &unknown),
        Err(LibraryError::NotFound(_))
    ));
}

#[test]
fn the_build_is_one_undo_step() {
    let (catalog, _) = catalog();
    let before = album(3);
    let mut session = AlbumSession::new(before.clone(), History::default());
    let (edit, label, summary) =
        build_edit(&catalog, session.album(), &BuildRequest::default(), None).unwrap();
    assert_eq!(label, "Built the album");
    let done = session.edit(&[edit], Some(label), 1.0).unwrap();
    assert_eq!(done.as_deref(), Some("Built the album"));
    assert_eq!(session.album().spreads.len(), summary.spreads);
    assert_eq!(placed(session.album()).len(), 6);

    let (_, again, _) =
        build_edit(&catalog, session.album(), &BuildRequest::default(), None).unwrap();
    assert_eq!(again, "Rebuilt the spreads");

    session.undo(2.0).unwrap();
    let back = session.album();
    assert_eq!(back.spreads, before.spreads, "undo gives the album back");
    assert_eq!(back.name, before.name);
}

#[test]
fn a_bursts_extra_shots_stay_out_and_are_counted() {
    use album_catalog::{Measure, Verdict, save_measures, save_verdicts};
    let (catalog, ids) = catalog();
    // Photos 6, 12 and 18 (no stars, not picked) are one burst led by 12.
    let conn = catalog.conn();
    let burst = [(6, 50), (12, 80), (18, 60)].map(|(i, score)| (i64::from(ids[i]), score));
    let measures: Vec<(i64, Measure)> = burst
        .iter()
        .map(|&(id, _)| (id, Measure::default()))
        .collect();
    save_measures(conn, 1, &measures).unwrap();
    let lead = i64::from(ids[12]);
    let verdicts: Vec<(i64, Verdict)> = burst
        .iter()
        .map(|&(id, score)| {
            let extra = id != lead;
            let verdict = Verdict {
                score: Some(score),
                issues: if extra { album_catalog::DUP } else { 0 },
                group: Some(lead),
            };
            (id, verdict)
        })
        .collect();
    save_verdicts(conn, &verdicts).unwrap();
    let request = BuildRequest {
        photos: PhotoChoice::Matching("rating<=0".into()),
        ..BuildRequest::default()
    };
    let (got, s) = used(&catalog, &request);
    assert_eq!(got, [0, 12, 24].map(|i| ids[i]));
    assert_eq!((s.photos, s.extras, s.no_room), (5, 2, 0));
}

#[test]
fn the_event_says_how_much_of_the_designs_auto_uses() {
    use album_layout::Mix;
    let auto = |event: &str| DesignChoice::Auto.mix(event);
    for event in [
        "wedding-kerala",
        "walima",
        "engagement",
        "haldi",
        "reception",
        "fashion",
    ] {
        assert_eq!(auto(event), Mix::Creative, "{event}");
    }
    for event in [
        "naming-ceremony",
        "first-rice",
        "birthday",
        "conference",
        "other",
        "no-such",
    ] {
        assert_eq!(auto(event), Mix::Mixed, "{event}");
    }
    assert_eq!(DesignChoice::Only(Mix::Simple).mix("fashion"), Mix::Simple);

    let (catalog, _) = catalog();
    let all = BuildRequest {
        photos: PhotoChoice::NotRejected,
        ..BuildRequest::default()
    };
    let (_, wedding) = used(&catalog, &all);
    assert_eq!(wedding.mix, Mix::Creative, "the album is a Kerala wedding");
    assert!(wedding.designs * 2 > wedding.spreads, "{wedding:?}");
    let simple = BuildRequest {
        designs: DesignChoice::Only(Mix::Simple),
        ..all
    };
    assert_eq!(used(&catalog, &simple).1.designs, 0);
}

#[test]
fn a_preview_counts_what_the_build_makes_in_colour() {
    let (catalog, _) = catalog();
    let folder = tempfile::tempdir().unwrap();
    let colors = SpreadColors::new(folder.path().to_owned());
    let base = album(1);
    let request = BuildRequest::default();
    let preview = plan(&catalog, &base, &request).unwrap();
    let (edit, _, made) = build_edit(&catalog, &base, &request, Some(&colors)).unwrap();
    assert_eq!(preview.summary, made);
    let Edit::ReplaceAll { album } = edit else {
        panic!("one edit for it all")
    };
    let layouts = |a: &Album| -> Vec<_> { a.spreads.iter().map(|s| s.template.clone()).collect() };
    assert_eq!(layouts(&album), layouts(&preview.build.album));
}
