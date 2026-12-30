use super::*;
use crate::test_photos::seeded;

/// The names a filter matches in the seeded catalog, sorted.
fn names(filter: &str) -> Vec<String> {
    names_in(&seeded(), filter)
}

fn names_in(catalog: &crate::Catalog, filter: &str) -> Vec<String> {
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
fn photos_by_id() {
    let all = names("");
    let of = |filter: &str| names(filter).len();
    assert_eq!(of("id:p0001"), 1);
    assert_eq!(of("id:p1,P2, "), 2);
    assert_eq!(of("id:1,p0002,p99"), 2);
    assert_eq!(of("id!=p1"), all.len() - 1);
    assert_eq!(of("id:p1,p2 and not id:p2"), 1);
    for wrong in [
        "id",
        "id:",
        "id:,",
        "id:IMG_1",
        "id:p1..p4",
        "id>=p1",
        "id:p1;2",
    ] {
        assert!(matches!(error(wrong), FilterError::Invalid(_)), "{wrong}");
    }
    assert!(error("shortlist:20").to_string().contains("Claude Code"));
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
    assert!(matches!(error("not smile"), FilterError::NotYet(_)));
}

#[test]
fn photo_checks() {
    let catalog = crate::test_photos::checked();
    let names = |f: &str| names_in(&catalog, f);
    assert_eq!(names("score>=70"), ["IMG_0401.jpg"]);
    assert_eq!(names("score:30..40"), ["DSC_1000.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("score:40..30"), ["DSC_1000.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("score<35"), ["DSC_1000.jpg"]);
    assert_eq!(names("issue"), ["DSC_1000.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("issue:soft"), ["IMG_0402.jpg"]);
    assert_eq!(names("soft"), ["IMG_0402.jpg"]);
    assert_eq!(names("issue:DARK"), ["DSC_1000.jpg"]);
    assert_eq!(names("issue:none"), ["IMG_0401.jpg"]);
    assert_eq!(names("issue!=soft").len(), 3, "the unchecked photo too");
    assert_eq!(names("sharp"), ["DSC_1000.jpg", "IMG_0401.jpg"]);
    assert_eq!(names("dup"), ["IMG_0402.jpg"]);
    assert_eq!(names("dup:best"), ["IMG_0401.jpg"]);
    assert_eq!(names("burst"), ["IMG_0401.jpg", "IMG_0402.jpg"]);
    assert_eq!(names("checked").len(), 3);
    assert_eq!(names("not checked"), ["DSC_1001.jpg"]);
    assert_eq!(
        names("not issue and not dup"),
        ["DSC_1001.jpg", "IMG_0401.jpg"]
    );
    assert_eq!(names("checked and not issue and not dup"), ["IMG_0401.jpg"]);
    assert_eq!(
        names("rating>=3 and score>=40"),
        ["IMG_0401.jpg", "IMG_0402.jpg"]
    );
    // Before any check, nothing is scored.
    assert!(names_in(&seeded(), "score>=0").is_empty());
}

#[test]
fn photo_check_words_explain_bad_values() {
    let text = |f: &str| error(f).to_string();
    assert!(
        text("score>=120").contains("0 to 100"),
        "{}",
        text("score>=120")
    );
    assert!(text("score").contains("score>=70"));
    assert!(text("issue:blurry").contains("soft, dark, bright, noisy or none"));
    assert!(text("issue:dup").contains("soft, dark"));
    assert!(text("dup:worst").contains("dup:best"));
}
