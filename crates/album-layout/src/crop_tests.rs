use serde::Deserialize;

use super::*;

fn whole(fw: f64, fh: f64) -> Keep {
    Keep {
        safe: Area {
            x0: 0.0,
            y0: 0.0,
            x1: fw,
            y1: fh,
        },
        band: None,
    }
}

fn face(x: f64, y: f64, w: f64, h: f64) -> Region {
    Region { x, y, w, h }
}

#[derive(Deserialize)]
struct Case {
    crop: Crop,
    expect: [f64; 4],
    frame: [f64; 2],
    image: [f64; 2],
}

#[test]
fn placement_matches_both_renderers() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("../../../fixtures/render/crop-cases.json")).unwrap();
    assert!(cases.len() >= 5);
    for c in cases {
        let got = placement(c.image[0], c.image[1], c.frame[0], c.frame[1], c.crop);
        for (g, e) in got.iter().zip(c.expect) {
            assert!((g - e).abs() < 1e-9, "{got:?} is not {:?}", c.expect);
        }
    }
}

#[test]
fn without_faces_the_crop_is_centred() {
    let c = smart_crop(6000.0, 4000.0, 100.0, 100.0, &[], &whole(100.0, 100.0));
    assert_eq!(c.crop, Crop::default());
    assert!((c.loss - 1.0 / 3.0).abs() < 1e-9);
    assert!((c.ppi - 6000.0 / 150.0 * 25.4).abs() < 1e-9);
    assert_eq!((c.cut, c.in_gutter), (0, 0));
    // A tall photo in a wide frame keeps a little more of its top.
    let tall = smart_crop(4000.0, 6000.0, 150.0, 100.0, &[], &whole(150.0, 100.0));
    assert!(tall.crop.cy < 0.5 && tall.crop.cx == 0.5);
}

#[test]
fn a_face_near_the_edge_stays_in_view() {
    let f = [face(0.05, 0.3, 0.1, 0.15)];
    let c = smart_crop(6000.0, 4000.0, 100.0, 100.0, &f, &whole(100.0, 100.0));
    assert_eq!(c.cut, 0);
    let [px, ..] = placement(6000.0, 4000.0, 100.0, 100.0, c.crop);
    assert_eq!(px, 0.0, "the photo's left edge is at the frame's left edge");
}

#[test]
fn faces_rise_toward_the_top_in_a_wide_frame() {
    // A portrait photo in a landscape frame: the face sits at about 40 % of the frame's height.
    let f = [face(0.4, 0.45, 0.2, 0.1)];
    let c = smart_crop(4000.0, 6000.0, 150.0, 100.0, &f, &whole(150.0, 100.0));
    let [_, py, _, ph] = placement(4000.0, 6000.0, 150.0, 100.0, c.crop);
    let centre = py + 0.5 * ph;
    assert!(
        (centre - 40.0).abs() < 3.0,
        "face centre at {centre} mm of 100"
    );
}

#[test]
fn faces_too_far_apart_keep_as_many_as_fit() {
    let f = [face(0.02, 0.4, 0.1, 0.15), face(0.88, 0.4, 0.1, 0.15)];
    let c = smart_crop(6000.0, 4000.0, 50.0, 100.0, &f, &whole(50.0, 100.0));
    assert_eq!(c.cut, 1);
}

#[test]
fn faces_keep_out_of_the_bleed_and_the_gutter() {
    // A full-bleed frame whose first 15 mm will be trimmed or are too near the trim.
    let keep = Keep {
        safe: Area {
            x0: 15.0,
            y0: 15.0,
            x1: 100.0,
            y1: 85.0,
        },
        band: None,
    };
    let f = [face(0.12, 0.4, 0.08, 0.12)];
    assert_eq!(
        judge(6000.0, 4000.0, 100.0, 100.0, Crop::default(), &f, &keep).cut,
        1
    );
    let c = smart_crop(6000.0, 4000.0, 100.0, 100.0, &f, &keep);
    assert_eq!(c.cut, 0, "{c:?}");
    // A frame across the fold: the gutter is 140–160 mm into it.
    let keep = Keep {
        band: Some((140.0, 160.0)),
        ..whole(300.0, 300.0)
    };
    let centred = [face(0.45, 0.3, 0.1, 0.15)];
    let plain = judge(
        6000.0,
        4000.0,
        300.0,
        300.0,
        Crop::default(),
        &centred,
        &keep,
    );
    assert_eq!(plain.in_gutter, 1);
    let c = smart_crop(6000.0, 4000.0, 300.0, 300.0, &centred, &keep);
    assert_eq!((c.cut, c.in_gutter), (0, 0), "{c:?}");
}

/// Small deterministic generator for the property test.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}

#[test]
fn faces_are_never_cut_when_the_frame_has_room_for_them() {
    let mut rng = Lcg(7);
    let mut checked = 0;
    for _ in 0..3000 {
        let (iw, ih) = (6000.0, 6000.0 / rng.range(0.6, 1.8));
        let fw = 100.0;
        let fh = fw / rng.range(0.4, 2.5);
        let n = 1 + (rng.next() * 3.0) as usize;
        let faces: Vec<Region> = (0..n)
            .map(|_| {
                let w = rng.range(0.03, 0.2);
                let h = w * iw / ih;
                face(
                    rng.range(0.0, 1.0 - w),
                    rng.range(0.0, (1.0 - h).max(0.0)),
                    w,
                    h.min(1.0),
                )
            })
            .collect();
        let wide = iw / ih > fw / fh;
        let shown = if wide {
            (fw / fh) / (iw / ih)
        } else {
            (iw / ih) / (fw / fh)
        };
        let (lo, hi) = faces.iter().fold((1.0f64, 0.0f64), |(lo, hi), f| {
            let (a, b) = if wide {
                (f.x, f.x + f.w)
            } else {
                (f.y, f.y + f.h)
            };
            (lo.min(a), hi.max(b))
        });
        let c = smart_crop(iw, ih, fw, fh, &faces, &whole(fw, fh));
        if hi - lo <= shown - 1e-9 {
            assert_eq!(c.cut, 0, "{faces:?} in {fw} × {fh}: {c:?}");
            checked += 1;
        }
        assert_eq!(c.crop.zoom, 1.0);
    }
    assert!(checked > 1000, "{checked} cases had room");
}
