use super::*;

fn row(id: i64, name: &str) -> PhotoRow {
    PhotoRow {
        id,
        name: name.into(),
        folder: "D:/Shoots/Wedding".into(),
        // 2026-12-20 16:30:05 as local wall-clock ms.
        taken_ms: Some(1_797_784_205_000),
        rating: 4,
        flag: 1,
        label: Some("red".into()),
        camera: Some("Nikon Z 6".into()),
        width: 6000,
        height: 4000,
        keywords: vec!["Bride".into(), "Ring".into()],
        missing: false,
        score: None,
        issues: 0,
        group: None,
    }
}

#[test]
fn check_fields_name_issues_and_bursts() {
    let mut best = row(12, "a.jpg");
    (best.score, best.group) = (Some(88), Some(12));
    let mut extra = row(13, "b.jpg");
    (extra.score, extra.issues, extra.group) = (Some(40), 1 | 2 | 16, Some(12));
    let unchecked = row(14, "c.jpg");
    let page = PhotoPage {
        rows: vec![best, extra, unchecked],
        total: 3,
    };
    let fields = parse_fields(Some("id,score,issues,dup")).unwrap();
    insta::assert_snapshot!(table(&page, &fields, 0), @r"
    id|score|issues|dup
    p0012|88||best
    p0013|40|soft dark|of p0012
    p0014|||
    1-3 of 3
    ");
    assert_eq!(
        parse_sort(Some("-score")).unwrap(),
        (PhotoSort::Score, true)
    );
    assert!(parse_sort(Some("sharpness")).unwrap_err().contains("score"));
}

#[test]
fn ids_are_short_and_forgiving() {
    assert_eq!(photo_id(412), "p0412");
    assert_eq!(photo_id(123_456), "p123456");
    let ids = parse_ids(&["p0415, P412".into(), "17 p0412".into()]).unwrap();
    assert_eq!(ids, [17, 412, 415]);
    let err = parse_ids(&["p12 x9 p-1".into()]).unwrap_err();
    assert!(err.contains("x9, p-1"), "{err}");
}

#[test]
fn fields_sorts_and_cursors() {
    assert_eq!(parse_fields(None).unwrap(), DEFAULT_FIELDS);
    assert_eq!(
        parse_fields(Some("ID|name, Size size")).unwrap(),
        [Field::Id, Field::Name, Field::Size]
    );
    let err = parse_fields(Some("id,faces")).unwrap_err();
    assert!(
        err.starts_with("Unknown field `faces`. Fields: id, name"),
        "{err}"
    );

    assert_eq!(parse_sort(None).unwrap(), (PhotoSort::Time, false));
    assert_eq!(
        parse_sort(Some("-rating")).unwrap(),
        (PhotoSort::Rating, true)
    );
    assert_eq!(
        parse_sort(Some("Imported")).unwrap(),
        (PhotoSort::Imported, false)
    );
    assert!(parse_sort(Some("faces")).is_err());

    assert_eq!(parse_cursor(None).unwrap(), 0);
    assert_eq!(parse_cursor(Some("c50")).unwrap(), 50);
    assert_eq!(parse_cursor(Some("next=c100")).unwrap(), 100);
    assert!(parse_cursor(Some("50")).is_err());

    assert_eq!(clamp_limit(None), 50);
    assert_eq!(clamp_limit(Some(0)), 1);
    assert_eq!(clamp_limit(Some(5000)), 200);

    assert_eq!(parse_flag("Pick").unwrap(), 1);
    assert_eq!(parse_flag("none").unwrap(), 0);
    assert!(parse_flag("maybe").is_err());
}

#[test]
fn tables_are_compact() {
    let mut second = row(415, "DSC|0415.jpg");
    second.taken_ms = None;
    second.flag = -1;
    second.label = None;
    second.rating = 0;
    second.missing = true;
    second.width = 0;
    let page = PhotoPage {
        rows: vec![row(412, "DSC_0412.jpg"), second],
        total: 37,
    };
    let fields = parse_fields(Some(
        "id,name,date,time,rating,flag,label,camera,size,keywords,missing",
    ))
    .unwrap();
    insta::assert_snapshot!(table(&page, &fields, 10), @r"
    id|name|date|time|rating|flag|label|camera|size|keywords|missing
    p0412|DSC_0412.jpg|2026-12-20|16:30:05|4|pick|red|Nikon Z 6|6000x4000|Bride, Ring|
    p0415|DSC 0415.jpg|||0|reject||Nikon Z 6||Bride, Ring|missing
    11-12 of 37 · next=c12
    ");

    let last = PhotoPage {
        rows: vec![row(1, "a.jpg")],
        total: 1,
    };
    assert_eq!(table(&last, &[Field::Id], 0), "id\np0001\n1-1 of 1");
    assert_eq!(
        table(&PhotoPage::default(), &DEFAULT_FIELDS, 0),
        "No photos match."
    );
}

#[test]
fn long_tables_stop_and_offer_the_rest() {
    let mut big = row(1, "a.jpg");
    big.folder = "x".repeat(2000);
    let page = PhotoPage {
        rows: vec![big; 200],
        total: 500,
    };
    let text = table(&page, &[Field::Id, Field::Folder], 0);
    assert!(text.len() <= MAX_TABLE_CHARS, "{} characters", text.len());
    assert!(
        text.ends_with("1-11 of 500 · next=c11"),
        "{}",
        &text[text.len() - 40..]
    );
}

#[test]
fn status_summarises_in_a_few_lines() {
    let counts = LibraryCounts {
        photos: 2031,
        picks: 120,
        rejects: 45,
        rated: 300,
        labelled: 12,
        missing: 6,
        without_preview: 400,
        checked: 1631,
        soft: 12,
        dark: 3,
        extras: 40,
        ..LibraryCounts::default()
    };
    let job = |id, state, done, message: &str| JobProgress {
        id,
        kind: JobKind::Previews,
        state,
        done,
        total: 2031,
        message: message.into(),
    };
    let jobs = [
        job(1, JobState::Done, 46, "Previews ready for 46 photos"),
        job(2, JobState::Running, 1631, "Making previews"),
    ];
    insta::assert_snapshot!(status("0.1.0", Some(("Wedding", &counts)), &jobs), @r"
    PixAlbum 0.1.0 · project Wedding
    photos 2031 · picks 120 · rejects 45 · rated 300 · labelled 12 · missing 6 (find them in the app) · without preview 400
    checked 1631/2031 · soft 12 · dark 3 · extra burst shots 40
    job previews running 1631/2031: Making previews
    last job previews done: Previews ready for 46 photos
    ");
    assert_eq!(
        status("0.1.0", None, &[]),
        "PixAlbum 0.1.0\nNo project open: open one in PixAlbum."
    );
}
