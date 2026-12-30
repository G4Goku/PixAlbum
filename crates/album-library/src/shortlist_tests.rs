use album_catalog::{Measure, NewPhoto, PhotoWriter, Verdict, save_measures, save_verdicts};

use super::*;

const MIN: i64 = 60 * 1000;

/// One photo of a test shoot.
#[derive(Clone, Copy, Default)]
struct Shot {
    /// Minutes after the first.
    at: i64,
    score: u8,
    issues: u8,
    /// The index of its burst's best shot.
    burst: Option<usize>,
    rating: u8,
    flag: i8,
}

/// Three parts of a day, two hours apart, of 60, 30 and 10 photos a minute apart, scoring 50 to
/// 89 in turn.
fn day() -> Vec<Shot> {
    let mut shots = Vec::new();
    for (start, count) in [(0, 60), (180, 30), (330, 10)] {
        for i in 0..count {
            shots.push(Shot {
                at: start + i,
                score: 50 + (i * 7 % 40) as u8,
                ..Shot::default()
            });
        }
    }
    shots
}

/// The shots in a catalog; ids are 1, 2, 3… in their order.
fn catalog(shots: &[Shot]) -> Catalog {
    let mut catalog = Catalog::open_in_memory().unwrap();
    let tx = catalog.begin_write().unwrap();
    let mut writer = PhotoWriter::default();
    let ids: Vec<i64> = shots
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let photo = NewPhoto {
                folder: "D:/Shoot".into(),
                name: format!("IMG_{i:03}.jpg"),
                fp: format!("fp{i}"),
                format: "jpeg".into(),
                width: 6000,
                height: 4000,
                orientation: 1,
                captured_ms: Some(1_800_000_000_000 + s.at * MIN),
                rating: s.rating,
                flag: s.flag,
                ..NewPhoto::default()
            };
            writer.insert(&tx, &photo).unwrap().unwrap()
        })
        .collect();
    let measures: Vec<_> = ids.iter().map(|&id| (id, Measure::default())).collect();
    save_measures(&tx, 1, &measures).unwrap();
    let verdicts: Vec<_> = shots
        .iter()
        .zip(&ids)
        .map(|(s, &id)| {
            let verdict = Verdict {
                score: Some(s.score),
                issues: s.issues,
                group: s.burst.map(|b| ids[b]),
            };
            (id, verdict)
        })
        .collect();
    save_verdicts(&tx, &verdicts).unwrap();
    tx.commit().unwrap();
    catalog
}

#[test]
fn covers_every_part_of_the_day_with_its_best_photos() {
    let shots = day();
    let catalog = catalog(&shots);
    let ids = shortlist(&catalog, 20).unwrap();
    assert_eq!(ids.len(), 20);
    assert!(ids.is_sorted(), "by time: {ids:?}");
    let part = |from: u32, to: u32| ids.iter().filter(|&&i| i > from && i <= to).count();
    assert_eq!((part(0, 60), part(60, 90), part(90, 100)), (12, 6, 2));
    let mean = |ids: &[u32]| {
        let sum: u32 = ids
            .iter()
            .map(|&i| u32::from(shots[i as usize - 1].score))
            .sum();
        sum / ids.len() as u32
    };
    let all: Vec<u32> = (1..=100).collect();
    assert!(mean(&ids) > mean(&all) + 8, "{} {}", mean(&ids), mean(&all));
    assert_eq!(ids, shortlist(&catalog, 20).unwrap(), "the same each time");
}

#[test]
fn leaves_out_rejects_faults_and_extra_burst_shots() {
    let mut shots = day();
    shots[3].flag = -1;
    shots[5].issues = 1;
    shots[11].burst = Some(10);
    shots[10].burst = Some(10);
    shots[10].score = 90;
    let ids = shortlist(&catalog(&shots), 1000).unwrap();
    assert_eq!(ids.len(), 97);
    for gone in [4, 6, 12] {
        assert!(!ids.contains(&gone), "{gone}");
    }
    assert!(ids.contains(&11), "the burst's best");
}

#[test]
fn keeps_the_owners_picks_and_stars_whatever_the_checks_say() {
    let mut shots = day();
    shots[7].flag = 1;
    shots[7].issues = 1;
    shots[70].rating = 2;
    shots[70].score = 1;
    let catalog = catalog(&shots);
    let ids = shortlist(&catalog, 10).unwrap();
    assert_eq!(ids.len(), 10);
    assert!(ids.contains(&8) && ids.contains(&71), "{ids:?}");
    assert_eq!(shortlist(&catalog, 1).unwrap(), [8, 71], "never fewer");
}

#[test]
fn a_dark_part_of_the_day_is_not_lost() {
    let mut shots = day();
    for s in &mut shots[90..] {
        s.issues = 2;
    }
    let ids = shortlist(&catalog(&shots), 20).unwrap();
    assert!(ids.iter().any(|&i| i > 90), "{ids:?}");
}

#[test]
fn becomes_ids_in_a_filter() {
    let catalog = catalog(&day());
    let same = |text: &str| assert_eq!(expand_shortlist(&catalog, text).unwrap(), text);
    same("");
    same("rating>=3 and name:\"shortlist:5\"");
    let ids: Vec<String> = shortlist(&catalog, 5)
        .unwrap()
        .iter()
        .map(u32::to_string)
        .collect();
    let ids = ids.join(",");
    let expanded = expand_shortlist(&catalog, "(Shortlist:5) and not dup").unwrap();
    assert_eq!(expanded, format!("(id:{ids}) and not dup"));
    assert_eq!(build_photos(catalog.conn(), &expanded).unwrap().len(), 5);
    for wrong in [
        "shortlist:0",
        "shortlist:many",
        "shortlist:",
        "shortlist:9999",
    ] {
        let why = expand_shortlist(&catalog, wrong).unwrap_err().to_string();
        assert!(why.contains("from 1 to 1000"), "{why}");
    }
    let empty = Catalog::open_in_memory().unwrap();
    assert!(expand_shortlist(&empty, "shortlist:5").is_err());
}
