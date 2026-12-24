use album_doc::{Rect, builtin_presets};

use super::*;
use crate::{Library, tokens_for};

fn preset(id: &str) -> &'static Preset {
    builtin_presets().iter().find(|p| p.id == id).unwrap()
}

fn photo(width: u32, height: u32) -> PhotoInfo {
    PhotoInfo {
        width,
        height,
        ..PhotoInfo::default()
    }
}

fn ranked<'a>(p: &Preset, style: &str, photos: &[PhotoInfo], recent: &[&str]) -> Vec<Ranked<'a>> {
    let fits = Library::builtin().fitting(p, style);
    rank(&fits, photos, p, &tokens_for(style, p), recent)
}

#[test]
fn rankings_hold_the_group_and_are_repeatable() {
    let p = preset("sheet-12x36");
    let group = vec![photo(6000, 4000), photo(4000, 6000), photo(6000, 4000)];
    let a = ranked(p, "editorial", &group, &[]);
    assert!(a.len() >= 5);
    assert!(
        a.iter()
            .all(|r| r.layout.photos == 3 && r.photos.len() == 3)
    );
    assert!(a.windows(2).all(|w| w[0].score >= w[1].score));
    for r in &a {
        let mut seen = r.photos.clone();
        seen.sort_unstable();
        assert_eq!(seen, [0, 1, 2], "{}: every photo once", r.layout.id);
    }
    let b = ranked(p, "editorial", &group, &[]);
    let ids = |v: &[Ranked]| v.iter().map(|r| r.layout.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&a), ids(&b));
}

#[test]
fn shapes_steer_the_choice() {
    let p = preset("square-12");
    let wide = vec![photo(6000, 4000); 4];
    let tall = vec![photo(4000, 6000); 4];
    let top_wide = &ranked(p, "editorial", &wide, &[])[0];
    let top_tall = &ranked(p, "editorial", &tall, &[])[0];
    assert_ne!(top_wide.layout.id, top_tall.layout.id);
    assert!(
        signature(&top_tall.slots).chars().all(|c| c == 'P'),
        "{}",
        top_tall.layout.id
    );
    assert!(
        signature(&top_wide.slots).chars().all(|c| c == 'L'),
        "{}",
        top_wide.layout.id
    );
}

#[test]
fn small_photos_never_print_below_half_the_dpi() {
    let p = preset("sheet-12x36");
    let group = vec![photo(3000, 2000)];
    let all = ranked(p, "modern-bold", &group, &[]);
    assert!(
        all.iter().all(|r| r.layout.id != "f1-panorama"),
        "36 in wide at 82 PPI"
    );
    for r in &all {
        assert!(
            r.crops[0].ppi >= 150.0,
            "{}: {}",
            r.layout.id,
            r.crops[0].ppi
        );
    }
    let low = all
        .iter()
        .find(|r| r.crops[0].ppi < 300.0)
        .expect("some print below 300");
    let why = low
        .reasons
        .iter()
        .find(|w| w.why == Why::Resolution)
        .unwrap();
    assert!(why.text.starts_with("prints at ") && why.text.ends_with(" PPI (300 wanted)"));
}

#[test]
fn faces_keep_out_of_the_gutter_and_the_trim() {
    // A panorama with a face right on the fold of a full-bleed spread: no crop can save it.
    let p = preset("sheet-12x36");
    let mut pano = photo(9000, 3000);
    pano.faces = vec![Region {
        x: 0.48,
        y: 0.3,
        w: 0.04,
        h: 0.12,
    }];
    let all = ranked(p, "modern-bold", &[pano], &[]);
    let pano_fit = all.iter().find(|r| r.layout.id == "f1-panorama").unwrap();
    assert!(pano_fit.reasons.iter().any(|w| w.why == Why::FacesInGutter));
    let top = &all[0];
    assert_eq!(
        (top.crops[0].cut, top.crops[0].in_gutter),
        (0, 0),
        "{}",
        top.layout.id
    );
}

#[test]
fn repeats_cost_points() {
    let p = preset("square-12");
    let group = vec![photo(6000, 4000); 2];
    let fresh = ranked(p, "editorial", &group, &[]);
    let id = fresh[0].layout.id.clone();
    let again = ranked(p, "editorial", &group, &[&id]);
    let before = again.iter().find(|r| r.layout.id == id).unwrap();
    assert!((fresh[0].score - before.score - 15.0).abs() < 1e-9);
    assert_eq!(before.reasons[0].text, "same layout as the spread before");
    assert_ne!(again[0].layout.id, id);
}

#[test]
fn heroes_get_the_best_photo() {
    let slot = |w: f64, h: f64, role: Role| SlotRect {
        role,
        rect: Rect {
            x: 0.0,
            y: 0.0,
            w,
            h,
        },
        bleeds: false,
    };
    let slots = [
        slot(100.0, 100.0, Role::Normal),
        slot(300.0, 200.0, Role::Hero),
        slot(60.0, 90.0, Role::Normal),
    ];
    let mut photos = vec![photo(6000, 4000), photo(6000, 4000), photo(4000, 6000)];
    photos[0].rating = 5;
    assert_eq!(assign(&slots, &photos), [1, 0, 2]);
    photos[1].pick = true;
    assert_eq!(assign(&slots, &photos)[1], 1, "a pick beats stars");
}
