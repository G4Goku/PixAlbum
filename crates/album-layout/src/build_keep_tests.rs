//! Auto Build with the photo checks: bursts thinned, low keep scores out first, heroes by score.

use super::*;

/// `shoot` with no stars or picks and keep scores spread over 30–89.
fn checked(n: usize, events: usize, seed: u64) -> Vec<BuildPhoto> {
    let mut photos = shoot(n, events, seed, false);
    for (i, p) in photos.iter_mut().enumerate() {
        p.info.rating = 0;
        p.info.pick = false;
        p.info.keep = Some(30 + (i * 37 % 60) as u8);
    }
    photos
}

fn keep_of(photos: &[BuildPhoto]) -> HashMap<u32, u8> {
    photos
        .iter()
        .map(|p| (p.photo.id, p.info.keep.unwrap()))
        .collect()
}

#[test]
fn extra_burst_shots_stay_out_and_each_best_is_placed() {
    let base = album("sheet-12x36", "minimal-classic");
    let mut photos = checked(90, 3, 3);
    // Bursts of three: photos 10–12, 40–42 and 70–72, the middle shot the best of each.
    let mut best = Vec::new();
    for start in [10, 40, 70] {
        let lead = photos[start + 1].photo.id;
        best.push(lead);
        for (k, p) in photos[start..start + 3].iter_mut().enumerate() {
            p.info.burst = Some(lead);
            p.info.keep = Some(if k == 1 { 95 } else { 60 });
        }
    }
    let b = run(&base, &photos, &BuildOptions::default());
    check_whole(&b, &base, &photos);
    let mut extras: Vec<u32> = b
        .left_out
        .iter()
        .filter(|l| l.why == LeftOutWhy::Extra)
        .map(|l| l.photo)
        .collect();
    extras.sort_unstable();
    let id = |i: usize| photos[i].photo.id;
    assert_eq!(extras, vec![id(10), id(12), id(40), id(42), id(70), id(72)]);
    assert!(
        b.left_out.iter().all(|l| l.why == LeftOutWhy::Extra),
        "the pacing has room for the rest"
    );
    let ids = placed(&b.album);
    assert!(best.iter().all(|id| ids.contains(id)));
}

#[test]
fn with_too_little_room_the_lowest_keep_scores_go_first_but_picks_stay() {
    let base = album("sheet-12x36", "minimal-classic");
    let mut photos = checked(200, 5, 11);
    // Picked photos with poor scores still beat unpicked good ones.
    for i in [5, 55, 105] {
        photos[i].info.pick = true;
        photos[i].info.keep = Some(20);
    }
    let options = BuildOptions {
        spreads: Some(20),
        ..BuildOptions::default()
    };
    let b = run(&base, &photos, &options);
    check_whole(&b, &base, &photos);
    assert!(b.left_out.iter().all(|l| l.why == LeftOutWhy::NoRoom));
    let ids = placed(&b.album);
    for i in [5, 55, 105] {
        assert!(ids.contains(&photos[i].photo.id), "pick {i} is kept");
    }
    let keep = keep_of(&photos);
    let mean = |ids: &mut dyn Iterator<Item = u32>| {
        let k: Vec<f64> = ids.map(|id| f64::from(keep[&id])).collect();
        k.iter().sum::<f64>() / k.len() as f64
    };
    let kept = mean(&mut ids.iter().copied().filter(|id| keep[id] != 20));
    let out = mean(&mut b.left_out.iter().map(|l| l.photo));
    assert!(out + 20.0 < kept, "left out keep {out:.1}, kept {kept:.1}");
    let worst_kept = ids
        .iter()
        .filter(|id| keep[*id] != 20)
        .map(|id| keep[id])
        .min()
        .unwrap();
    let best_out = b.left_out.iter().map(|l| keep[&l.photo]).max().unwrap();
    assert!(
        best_out <= worst_kept,
        "no photo left out scores above one kept"
    );
}

#[test]
fn each_hero_is_its_chapters_best_scored_wide_photo_unless_one_is_picked() {
    let base = album("sheet-12x36", "minimal-classic");
    let mut photos = checked(90, 3, 3);
    for p in &mut photos {
        p.info.keep = p.info.keep.map(|k| k.min(90));
    }
    // In each event of 30, photo 17 is a wide 24 MP shot scoring 99.
    for e in 0..3 {
        let p = &mut photos[e * 30 + 17];
        (p.info.width, p.info.height, p.info.keep) = (6000, 4000, Some(99));
    }
    // In the first event, a picked wide shot with a poor score outranks it.
    let picked = &mut photos[4];
    (picked.info.width, picked.info.height) = (6000, 4000);
    (picked.info.pick, picked.info.keep) = (true, Some(35));
    let b = run(&base, &photos, &BuildOptions::default());
    check_whole(&b, &base, &photos);
    assert_eq!(b.chapters.len(), 3);
    let heroes: Vec<Vec<u32>> = b
        .chapters
        .iter()
        .map(|ch| {
            assert!(b.spreads[ch.first].hero);
            placed_in(&b.album.spreads[ch.first])
        })
        .collect();
    let id = |i: usize| photos[i].photo.id;
    assert_eq!(heroes, vec![vec![id(4)], vec![id(47)], vec![id(77)]]);
}
