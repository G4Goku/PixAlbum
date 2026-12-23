use super::*;
use crate::test_photos::seeded;

fn ids(conn: &Connection) -> Vec<i64> {
    let mut stmt = conn.prepare("SELECT id FROM photos ORDER BY id").unwrap();
    stmt.query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

#[test]
fn checks_changes() {
    assert!(MarkSet::default().check().is_err());
    let rate = |r| MarkSet {
        rating: Some(r),
        ..MarkSet::default()
    };
    assert!(rate(5).check().is_ok());
    assert!(rate(6).check().is_err());
    let flag = MarkSet {
        flag: Some(2),
        ..MarkSet::default()
    };
    assert!(flag.check().is_err());
    for (label, ok) in [("Red", true), ("none", true), ("orange", false)] {
        let set = MarkSet {
            label: Some(label.into()),
            ..MarkSet::default()
        };
        assert_eq!(set.check().is_ok(), ok, "{label}");
    }
}

#[test]
fn applies_only_what_is_set() {
    let before = Marks {
        rating: 2,
        flag: 1,
        label: Some("red".into()),
    };
    let set = MarkSet {
        rating: Some(4),
        label: Some("NONE".into()),
        ..MarkSet::default()
    };
    assert_eq!(
        set.apply(&before),
        Marks {
            rating: 4,
            flag: 1,
            label: None
        }
    );
    let blue = MarkSet {
        label: Some("Blue".into()),
        ..MarkSet::default()
    };
    assert_eq!(blue.apply(&before).label.as_deref(), Some("blue"));
}

#[test]
fn describes_changes() {
    let set = |rating, flag, label: Option<&str>| MarkSet {
        rating,
        flag,
        label: label.map(str::to_string),
    };
    assert_eq!(
        set(Some(4), None, None).describe(3),
        "Rated 3 photos 4 stars"
    );
    assert_eq!(set(Some(1), None, None).describe(1), "Rated 1 photo 1 star");
    assert_eq!(
        set(Some(0), None, None).describe(2),
        "Cleared the rating of 2 photos"
    );
    assert_eq!(set(None, Some(1), None).describe(1), "Picked 1 photo");
    assert_eq!(set(None, Some(-1), None).describe(5), "Rejected 5 photos");
    assert_eq!(set(None, Some(0), None).describe(5), "Unflagged 5 photos");
    assert_eq!(
        set(None, None, Some("Red")).describe(2),
        "Labelled 2 photos red"
    );
    assert_eq!(
        set(None, None, Some("none")).describe(1),
        "Cleared the label of 1 photo"
    );
    assert_eq!(
        set(Some(3), Some(1), None).describe(2),
        "Marked 2 photos: 3 stars, picked"
    );
    assert_eq!(
        set(Some(0), Some(-1), Some("None")).describe(1),
        "Marked 1 photo: no rating, rejected, no label"
    );
}

#[test]
fn reads_and_writes_marks_and_finds_originals() {
    let catalog = seeded();
    let conn = catalog.conn();
    let all = ids(conn);
    let read = read_marks(conn, &[all[1], 9999, all[0]]).unwrap();
    assert_eq!(read.len(), 2, "unknown ids are left out");
    assert_eq!(read[0].0, all[1]);
    assert_eq!(read[1].1.rating, 5);

    let new = Marks {
        rating: 1,
        flag: -1,
        label: Some("blue".into()),
    };
    write_marks(conn, [(all[0], &new)]).unwrap();
    assert_eq!(read_marks(conn, &all[..1]).unwrap()[0].1, new);

    let paths = photo_paths(conn, &[all[0], 9999]).unwrap();
    assert_eq!(paths.len(), 1);
    assert_eq!(
        paths[0].1,
        PathBuf::from("D:/Shoots/Wedding").join("IMG_0401.jpg")
    );
}
