use album_doc::PhotoRef;

use super::*;

/// Photo `id` in burst `burst` with keep score `keep`.
fn shot(id: u32, burst: Option<u32>, keep: Option<u8>) -> BuildPhoto {
    BuildPhoto {
        photo: PhotoRef {
            id,
            fp: format!("fp{id}"),
        },
        taken_ms: Some(i64::from(id) * 1000),
        info: PhotoInfo {
            width: 6000,
            height: 4000,
            keep,
            burst,
            ..PhotoInfo::default()
        },
    }
}

fn thin(photos: &[BuildPhoto]) -> (Vec<u32>, Vec<u32>) {
    let all: Vec<usize> = (0..photos.len()).collect();
    let (kept, left) = thin_bursts(photos, &all);
    assert!(left.iter().all(|l| l.why == LeftOutWhy::Extra));
    (
        kept.iter().map(|&i| photos[i].photo.id).collect(),
        left.iter().map(|l| l.photo).collect(),
    )
}

#[test]
fn a_burst_keeps_only_its_best() {
    let photos = [
        shot(1, None, Some(70)),
        shot(2, Some(3), Some(60)),
        shot(3, Some(3), Some(90)),
        shot(4, Some(3), Some(40)),
        shot(5, None, Some(20)),
    ];
    assert_eq!(thin(&photos), (vec![1, 3, 5], vec![2, 4]));
}

#[test]
fn picked_or_starred_shots_stay_and_then_the_best_goes() {
    let mut photos = [
        shot(1, Some(2), Some(50)),
        shot(2, Some(2), Some(95)),
        shot(3, Some(2), Some(60)),
    ];
    photos[0].info.rating = 2;
    photos[2].info.pick = true;
    assert_eq!(thin(&photos), (vec![1, 3], vec![2]));
}

#[test]
fn all_picks_are_all_kept() {
    let mut photos = [shot(1, Some(1), Some(90)), shot(2, Some(1), Some(30))];
    for p in &mut photos {
        p.info.pick = true;
    }
    assert_eq!(thin(&photos), (vec![1, 2], vec![]));
}

#[test]
fn a_burst_without_its_best_keeps_the_top_remaining_shot() {
    // Burst 9's best (photo 9) was rejected, so it is not among the photos given.
    let photos = [shot(4, Some(9), Some(55)), shot(5, Some(9), Some(70))];
    assert_eq!(thin(&photos), (vec![5], vec![4]));
}

#[test]
fn ties_keep_the_first_and_photos_outside_bursts_stay() {
    let photos = [
        shot(1, Some(1), None),
        shot(2, Some(1), None),
        shot(3, None, None),
        shot(4, None, None),
    ];
    assert_eq!(thin(&photos), (vec![1, 3, 4], vec![2]));
}

#[test]
fn worth_puts_picks_then_stars_then_the_keep_score_first() {
    let p = |pick, rating, keep| PhotoInfo {
        pick,
        rating,
        keep,
        ..PhotoInfo::default()
    };
    assert!(worth(&p(true, 0, Some(10))) > worth(&p(false, 5, Some(99))));
    assert!(worth(&p(false, 1, Some(10))) > worth(&p(false, 0, Some(99))));
    assert!(worth(&p(false, 0, Some(60))) > worth(&p(false, 0, None)));
    assert!(worth(&p(false, 0, None)) > worth(&p(false, 0, Some(45))));
}
