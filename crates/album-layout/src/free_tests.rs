use album_doc::{Preset, Rect, builtin_presets};

use super::*;

fn preset(id: &str) -> Preset {
    builtin_presets()
        .iter()
        .find(|p| p.id == id)
        .unwrap()
        .clone()
}

fn inside(r: &Rect, area: &Rect) -> bool {
    const E: f64 = 1e-9;
    r.x >= area.x - E
        && r.y >= area.y - E
        && r.x + r.w <= area.x + area.w + E
        && r.y + r.h <= area.y + area.h + E
}

/// Same steps as the other property tests: a small LCG, so failures repeat.
struct Lcg(u64);

impl Lcg {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[test]
fn free_space_never_overlaps_or_leaves_a_page() {
    let mut r = Lcg(11);
    let sides = [
        Side::Top,
        Side::Bottom,
        Side::Left,
        Side::Right,
        Side::Middle,
    ];
    for preset in builtin_presets() {
        let spread = preset.spread();
        let areas = safe_areas(preset);
        for _ in 0..40 {
            let n = 1 + (r.unit() * 8.0) as usize;
            let obstacles: Vec<Rect> = (0..n)
                .map(|_| Rect {
                    x: r.unit() * spread.w * 0.9,
                    y: r.unit() * spread.h * 0.9,
                    w: 10.0 + r.unit() * spread.w * 0.3,
                    h: 10.0 + r.unit() * spread.h * 0.3,
                })
                .collect();
            for side in sides {
                let Some(f) = free_space(preset, &obstacles, side, 3.0) else {
                    continue;
                };
                assert!(f.w > 0.0 && f.h > 0.0, "{}: {f:?}", preset.id);
                assert!(
                    areas.iter().any(|a| inside(&f, a)),
                    "{} {side:?}: {f:?} leaves the safe area",
                    preset.id
                );
                for o in &obstacles {
                    assert!(
                        !overlaps(&inflate(o, 3.0), &f),
                        "{} {side:?}: {f:?} is within 3 mm of {o:?}",
                        preset.id
                    );
                }
                if let Some(fold) = preset.fold_x() {
                    assert!(
                        f.x + f.w <= fold || f.x >= fold,
                        "{}: crosses the fold",
                        preset.id
                    );
                }
            }
        }
    }
}

#[test]
fn an_empty_spread_offers_a_whole_page() {
    let sheet = preset("sheet-12x36");
    let areas = safe_areas(&sheet);
    let f = free_space(&sheet, &[], Side::Middle, 3.0).unwrap();
    assert!(areas.contains(&f));
    assert_eq!(free_space(&sheet, &[], Side::Right, 3.0), Some(areas[1]));
    assert_eq!(free_space(&sheet, &[], Side::Left, 3.0), Some(areas[0]));
}

#[test]
fn each_side_takes_its_own_band() {
    let sheet = preset("sheet-12x36");
    let [left, right] = safe_areas(&sheet)[..] else {
        panic!("a sheet has two pages");
    };
    // A wide frame on each page, leaving 40 mm free above and 70 mm below on the left page and
    // 20 mm above and 30 mm below on the right one.
    let frame = |area: &Rect, above: f64, below: f64| Rect {
        x: area.x,
        y: area.y + above,
        w: area.w,
        h: area.h - above - below,
    };
    let frames = [frame(&left, 40.0, 70.0), frame(&right, 20.0, 30.0)];
    let top = free_space(&sheet, &frames, Side::Top, 0.0).unwrap();
    assert_eq!((top.x, top.y, top.h), (left.x, left.y, 40.0));
    let bottom = free_space(&sheet, &frames, Side::Bottom, 0.0).unwrap();
    assert_eq!(bottom.y + bottom.h, left.y + left.h);
    assert!((bottom.h - 70.0).abs() < 1e-9);
    let on_right = free_space(&sheet, &frames, Side::Right, 0.0).unwrap();
    assert!(inside(&on_right, &right));
    assert!((on_right.h - 30.0).abs() < 1e-9);
    // A gap of 5 mm takes 5 mm off each band.
    let gapped = free_space(&sheet, &frames, Side::Bottom, 5.0).unwrap();
    assert!((gapped.h - 65.0).abs() < 1e-9);
}

#[test]
fn a_full_page_has_no_room() {
    // A one-page spread (user presets can be single pages; the built-in ones fold).
    let mut one = preset("square-12");
    one.pages_per_spread = 1;
    let single = &one;
    let s = single.spread();
    let all = Rect {
        x: 0.0,
        y: 0.0,
        w: s.w,
        h: s.h,
    };
    for side in [
        Side::Top,
        Side::Bottom,
        Side::Left,
        Side::Right,
        Side::Middle,
    ] {
        assert_eq!(free_space(single, &[all], side, 0.0), None);
    }
    let half = Rect {
        w: s.w / 2.0,
        ..all
    };
    let left = free_space(single, &[half], Side::Left, 0.0);
    assert_eq!(left, None, "the left edge is covered");
    assert!(free_space(single, &[half], Side::Right, 0.0).is_some());
}
