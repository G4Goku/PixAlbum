use album_imaging::judge::{DUP, SOFT};

use super::*;

const SCENE: u64 = 0x0f0f_3c3c_aaaa_5555;
const OTHER: u64 = !SCENE;

fn row(id: i64, taken_ms: Option<i64>, acuity: f32, hash: u64) -> ShootRow {
    ShootRow {
        id,
        taken_ms,
        measure: Measure {
            sharp: 100.0 * acuity,
            acuity,
            luma: 0.45,
            shadows: 0.1,
            highlights: 0.8,
            clip_high: 0.0,
            clip_low: 0.0,
            noise: 1.0,
            hash,
        },
        verdict: Verdict::default(),
    }
}

/// Hashes far from each other and from SCENE.
fn scattered(id: i64) -> u64 {
    (id as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
}

/// Stores the changes, as the job does, so a second pass sees them.
fn apply(rows: &mut [ShootRow], changed: &[(i64, Verdict)]) {
    for (id, v) in changed {
        rows.iter_mut().find(|r| r.id == *id).unwrap().verdict = *v;
    }
}

fn verdict(rows: &[ShootRow], changed: &[(i64, Verdict)], id: i64) -> Verdict {
    changed
        .iter()
        .find(|(i, _)| *i == id)
        .map(|(_, v)| *v)
        .unwrap_or_else(|| rows.iter().find(|r| r.id == id).unwrap().verdict)
}

#[test]
fn a_burst_is_one_group_led_by_its_sharpest_shot() {
    let mut rows = vec![
        row(1, Some(0), 0.30, SCENE),
        row(2, Some(400), 0.55, SCENE ^ 0b101),
        row(3, Some(800), 0.40, SCENE ^ 0b1),
        row(4, Some(1_200), 0.35, SCENE ^ 0b11 << 20),
        // A different scene in the same second, and the first scene again ten minutes later.
        row(5, Some(1_500), 0.50, OTHER),
        row(6, Some(600_000), 0.50, SCENE),
    ];
    let changed = judge_shoot(&rows);
    for id in 1..=4 {
        assert_eq!(verdict(&rows, &changed, id).group, Some(2), "photo {id}");
    }
    assert_eq!(verdict(&rows, &changed, 2).issues & DUP, 0);
    for id in [1, 3, 4] {
        assert_ne!(verdict(&rows, &changed, id).issues & DUP, 0, "photo {id}");
    }
    assert_eq!(verdict(&rows, &changed, 5).group, None);
    assert_eq!(verdict(&rows, &changed, 6).group, None);

    // Nothing changed, nothing to write.
    apply(&mut rows, &changed);
    assert!(judge_shoot(&rows).is_empty());
}

#[test]
fn a_chain_of_near_copies_links_into_one_group() {
    // 1 and 3 are 16 bits apart, too far on their own, but each is near 2.
    let rows = vec![
        row(1, Some(0), 0.5, SCENE),
        row(2, Some(1_000), 0.6, SCENE ^ 0xff),
        row(3, Some(2_000), 0.4, SCENE ^ 0xffff),
    ];
    let changed = judge_shoot(&rows);
    assert!(changed.iter().all(|(_, v)| v.group == Some(2)));
    assert_eq!(changed.len(), 3);
}

#[test]
fn photos_without_a_time_are_compared_in_import_order() {
    let mut rows = vec![row(1, Some(0), 0.5, SCENE)];
    rows.extend((2..=10).map(|id| row(id, None, 0.5, scattered(id))));
    rows[2].measure.hash = SCENE; // photo 3
    rows[3].measure.hash = SCENE ^ 1; // photo 4, its neighbour
    rows[9].measure.hash = SCENE ^ 2; // photo 10
    let changed = judge_shoot(&rows);
    assert_eq!(
        verdict(&rows, &changed, 3).group,
        verdict(&rows, &changed, 4).group
    );
    assert!(verdict(&rows, &changed, 3).group.is_some());
    // Photo 10 is the same scene but six photos after 4: too far apart.
    assert_eq!(verdict(&rows, &changed, 10).group, None);
    // The timed photo is never compared with the untimed ones.
    assert_eq!(verdict(&rows, &changed, 1).group, None);
}

#[test]
fn soft_photos_are_flagged_against_the_shoot_and_score_lower() {
    let mut rows: Vec<_> = (1..=9)
        .map(|id| row(id, Some(id * 60_000), 0.5, scattered(id)))
        .collect();
    rows.push(row(10, Some(900_000), 0.08, 0x1234_5678_9abc_def0));
    let changed = judge_shoot(&rows);
    let soft = verdict(&rows, &changed, 10);
    let clean = verdict(&rows, &changed, 1);
    assert_ne!(soft.issues & SOFT, 0);
    assert_eq!(clean.issues, 0);
    assert!(soft.score < clean.score);
    assert!(changed.iter().all(|(_, v)| v.score.is_some()));
}

#[test]
fn the_catalog_names_the_same_issue_bits() {
    use album_catalog::{FAULTS, ISSUES};
    use album_imaging::judge::{BRIGHT, DARK, NOISY};
    let bit = |name: &str| ISSUES.iter().find(|(_, n)| *n == name).unwrap().0;
    assert_eq!(
        [
            bit("soft"),
            bit("dark"),
            bit("bright"),
            bit("noisy"),
            bit("dup")
        ],
        [SOFT, DARK, BRIGHT, NOISY, DUP]
    );
    assert_eq!(FAULTS, SOFT | DARK | BRIGHT | NOISY);
    assert_eq!(album_catalog::DUP, DUP);
}
