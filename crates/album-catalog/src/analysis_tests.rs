use super::*;
use crate::{Catalog, NewPhoto, PhotoWriter, SCHEMA_VERSION, set_preview_state};

fn photo(name: &str, preview_state: u8, captured_ms: Option<i64>) -> NewPhoto {
    NewPhoto {
        folder: "D:/shoot".into(),
        name: name.into(),
        fp: format!("fp-{name}"),
        format: "jpeg".into(),
        orientation: 1,
        preview_state,
        captured_ms,
        ..NewPhoto::default()
    }
}

/// A, B and C with previews ready (C has no time), D still waiting for its preview.
fn catalog() -> (Catalog, [i64; 4]) {
    let catalog = Catalog::open_in_memory().unwrap();
    let mut writer = PhotoWriter::default();
    let conn = catalog.conn();
    let mut add = |p: NewPhoto| writer.insert(conn, &p).unwrap().unwrap();
    let ids = [
        add(photo("A.jpg", PREVIEW_READY, Some(2_000))),
        add(photo("B.jpg", PREVIEW_READY, Some(1_000))),
        add(photo("C.jpg", PREVIEW_READY, None)),
        add(photo("D.jpg", 0, Some(3_000))),
    ];
    (catalog, ids)
}

fn measure(sharp: f32, hash: u64) -> Measure {
    Measure {
        sharp,
        acuity: 0.5,
        luma: 0.45,
        hash,
        ..Measure::default()
    }
}

fn pending_ids(conn: &Connection, version: u32) -> Vec<i64> {
    pending_analysis(conn, version)
        .unwrap()
        .iter()
        .map(|p| p.id)
        .collect()
}

#[test]
fn the_schema_has_the_analysis_table() {
    let (catalog, _) = catalog();
    assert_eq!(SCHEMA_VERSION, 2);
    assert_eq!(catalog.schema_version().unwrap(), 2);
}

#[test]
fn pending_lists_ready_previews_until_measured_by_this_version() {
    let (catalog, [a, b, c, d]) = catalog();
    let conn = catalog.conn();
    assert_eq!(pending_ids(conn, 1), [a, b, c]);
    assert_eq!(pending_analysis(conn, 1).unwrap()[0].fp, "fp-A.jpg");

    save_measures(conn, 1, &[(a, measure(10.0, 1)), (b, measure(5.0, 2))]).unwrap();
    assert_eq!(pending_ids(conn, 1), [c]);
    // A newer analysis measures everything again.
    assert_eq!(pending_ids(conn, 2), [a, b, c]);

    set_preview_state(conn, &[d], PREVIEW_READY).unwrap();
    assert_eq!(pending_ids(conn, 1), [c, d]);
    conn.execute("UPDATE photos SET missing = 1 WHERE id = ?1", [c])
        .unwrap();
    assert_eq!(pending_ids(conn, 1), [d]);
}

#[test]
fn measures_and_verdicts_read_back_in_time_order() {
    let (catalog, [a, b, c, _]) = catalog();
    let conn = catalog.conn();
    let top_bit = 0x8000_0000_0000_00ff;
    save_measures(
        conn,
        1,
        &[
            (a, measure(10.0, top_bit)),
            (b, measure(5.0, 2)),
            (c, measure(1.0, 3)),
        ],
    )
    .unwrap();
    let rows = shoot_rows(conn).unwrap();
    // B was taken before A; C has no time and comes last.
    assert_eq!(rows.iter().map(|r| r.id).collect::<Vec<_>>(), [b, a, c]);
    assert_eq!(rows[1].measure, measure(10.0, top_bit));
    assert_eq!(rows[1].taken_ms, Some(2_000));
    assert_eq!(rows[2].taken_ms, None);
    assert_eq!(rows[0].verdict, Verdict::default());

    let best = Verdict {
        score: Some(88),
        issues: 0,
        group: Some(a),
    };
    let extra = Verdict {
        score: Some(70),
        issues: 16,
        group: Some(a),
    };
    save_verdicts(conn, &[(a, best), (b, extra)]).unwrap();
    let rows = shoot_rows(conn).unwrap();
    assert_eq!(rows[0].verdict, extra);
    assert_eq!(rows[1].verdict, best);

    // Measuring again keeps the verdict until the next shoot pass.
    save_measures(conn, 2, &[(a, measure(12.0, 9))]).unwrap();
    let again = shoot_rows(conn).unwrap();
    assert_eq!(again[1].measure.sharp, 12.0);
    assert_eq!(again[1].verdict, best);
}

#[test]
fn counts_follow_previews_and_measures_and_rows_go_with_their_photo() {
    let (catalog, [a, b, ..]) = catalog();
    let conn = catalog.conn();
    let counts = |v| analysis_counts(conn, v).unwrap();
    assert_eq!(
        counts(1),
        AnalysisCounts {
            analysed: 0,
            waiting: 4
        }
    );
    save_measures(conn, 1, &[(a, measure(1.0, 1)), (b, measure(1.0, 2))]).unwrap();
    assert_eq!(
        counts(1),
        AnalysisCounts {
            analysed: 2,
            waiting: 2
        }
    );
    assert_eq!(counts(2).analysed, 0);

    conn.execute("DELETE FROM photos WHERE id = ?1", [a])
        .unwrap();
    assert_eq!(shoot_rows(conn).unwrap().len(), 1);
    assert_eq!(
        counts(1),
        AnalysisCounts {
            analysed: 1,
            waiting: 2
        }
    );
}
