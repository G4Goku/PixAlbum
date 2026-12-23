use super::*;
use crate::test_photos::seeded;

/// The names a filter matches in the seeded catalog, sorted.
fn names(filter: &str) -> Vec<String> {
    let catalog = seeded();
    let f = parse(filter).unwrap_or_else(|e| panic!("{filter}: {e}"));
    let sql = format!(
        "SELECT p.name FROM photos p WHERE {} ORDER BY p.name",
        f.sql
    );
    let mut stmt = catalog.conn().prepare(&sql).unwrap();
    stmt.query_map(rusqlite::params_from_iter(f.params), |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap()
}

fn error(filter: &str) -> FilterError {
    parse(filter).expect_err(filter)
}

#[test]
fn empty_matches_everything() {
    assert_eq!(names("").len(), 4);
    assert_eq!(names("   ").len(), 4);
}

#[test]
fn ratings_flags_and_labels() {
    assert_eq!(names("rating>=3"), ["IMG_0401.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("rating:0"), ["DSC_1000.jpg"]);
    assert_eq!(names("rating!=5").len(), 3);
    assert_eq!(names("rating:1..3"), ["DSC_1001.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("flag:pick"), ["IMG_0401.jpg"]);
    assert_eq!(names("pick"), ["IMG_0401.jpg"]);
    assert_eq!(names("reject"), ["DSC_1000.jpg"]);
    assert_eq!(names("flag:none"), ["DSC_1001.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("label:GREEN"), ["IMG_0402.jpg"]);
    assert_eq!(names("label:none"), ["DSC_1000.jpg", "DSC_1001.jpg"]);
    assert_eq!(names("label!=none"), ["IMG_0401.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("missing"), ["DSC_1001.jpg"]);
}

#[test]
fn camera_keyword_and_name() {
    assert_eq!(names("camera:\"Z 6\""), ["IMG_0401.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("camera:\"canon eos\""), ["DSC_1000.jpg"]);
    assert_eq!(names("keyword:bride"), ["IMG_0401.jpg"]);
    assert_eq!(names("name:IMG_04*"), ["IMG_0401.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("name:DSC_100?.jpg"), ["DSC_1000.jpg", "DSC_1001.jpg"]);
    assert_eq!(names("name:0402"), ["IMG_0402.jpg"]);
    // `_` is literal, not "any character".
    assert!(names("name:IMG_0_01").is_empty());
}

#[test]
fn dates_and_times() {
    assert_eq!(names("date:2026-12-20"), ["IMG_0401.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("date:2026-12-20..2026-12-21").len(), 3);
    assert_eq!(names("date>2026-12-20"), ["DSC_1000.jpg"]);
    assert_eq!(names("date<=2026-12-20").len(), 2);
    assert_eq!(names("time:16:00..18:45"), ["IMG_0401.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("time:16:00..18:44"), ["IMG_0401.jpg"]);
    // Across midnight.
    assert_eq!(names("time:18:00..01:00"), ["DSC_1000.jpg", "IMG_0402.jpg"]);
}

#[test]
fn and_or_not_and_brackets() {
    assert_eq!(names("rating>=3 and not pick"), ["IMG_0402.jpg"]);
    assert_eq!(names("rating>=3 not pick"), ["IMG_0402.jpg"]);
    assert_eq!(names("pick or reject"), ["DSC_1000.jpg", "IMG_0401.jpg"]);
    assert_eq!(
        names("camera:nikon and (label:red or label:green) and rating>3"),
        ["IMG_0401.jpg"]
    );
    assert_eq!(names("NOT (pick OR reject)").len(), 2);
    // "and" binds tighter than "or".
    assert_eq!(
        names("reject or pick and rating:3"),
        ["DSC_1000.jpg"],
        "reject or (pick and rating:3)"
    );
}

#[test]
fn values_never_reach_the_sql() {
    let f = parse("keyword:\"x') OR 1=1 --\" name:%").unwrap();
    assert!(!f.sql.contains("1=1"));
    assert_eq!(f.params.len(), 2);
    assert!(names("keyword:\"x') OR 1=1 --\"").is_empty());
    // `%` is literal too.
    assert!(names("name:%").is_empty());
}

#[test]
fn explains_mistakes() {
    for bad in [
        "rating>=9",
        "rating",
        "flag:maybe",
        "label:orange",
        "date:2026-13-01",
        "time:16:00",
        "time:25:00..26:00",
        "(pick",
        "pick)",
        "pick and",
        "or pick",
        "camera:\"Z 6",
        "rating~3",
        "colour>red",
    ] {
        assert!(
            matches!(error(bad), FilterError::Invalid(_)),
            "{bad} should be invalid"
        );
    }
    let unknown = error("shoes:red").to_string();
    assert!(
        unknown.contains("shoes") && unknown.contains("rating>=3"),
        "{unknown}"
    );
}

#[test]
fn ai_fields_are_not_yet_available() {
    assert_eq!(error("faces>=2"), FilterError::NotYet("faces".into()));
    assert_eq!(
        error("pick and moment:ceremony"),
        FilterError::NotYet("moment".into())
    );
    assert!(matches!(error("not dup"), FilterError::NotYet(_)));
}
