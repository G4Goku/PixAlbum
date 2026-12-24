use super::*;

fn device(px_per_mm: f64, bleed_mm: f64, w_mm: f64, h_mm: f64) -> Device {
    Device {
        px_per_mm,
        bleed_mm,
        width: ((w_mm + 2.0 * bleed_mm) * px_per_mm).round() as u32,
        height: ((h_mm + 2.0 * bleed_mm) * px_per_mm).round() as u32,
    }
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

fn crop(cx: f64, cy: f64, zoom: f64) -> Crop {
    Crop { cx, cy, zoom }
}

/// The layer's corners land on whole device pixels.
fn on_pixels(d: &Device, area: Rect, p: &LayerPlan) {
    let edges = [
        (p.dst.x + area.x + d.bleed_mm) * d.px_per_mm,
        (p.dst.y + area.y + d.bleed_mm) * d.px_per_mm,
        p.dst.w * d.px_per_mm,
        p.dst.h * d.px_per_mm,
    ];
    for e in edges {
        assert!(
            (e - e.round()).abs() < 1e-6,
            "{e} is not a whole pixel ({p:?})"
        );
    }
    assert_eq!((p.dst.w * d.px_per_mm).round() as u32, p.width);
    assert_eq!((p.dst.h * d.px_per_mm).round() as u32, p.height);
}

#[derive(serde::Deserialize)]
struct Case {
    crop: Crop,
    expect: [f64; 4],
    frame: [f64; 2],
    image: [f64; 2],
}

#[test]
fn source_rectangles_follow_the_shared_crop_cases() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/render/crop-cases.json"
    );
    let cases: Vec<Case> = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert!(cases.len() >= 8);
    let s = 10.0;
    for (i, c) in cases.iter().enumerate() {
        let [fw, fh] = c.frame;
        let [iw, ih] = c.image;
        let [ex, ey, ew, eh] = c.expect;
        let d = device(s, 0.0, fw, fh);
        let area = rect(0.0, 0.0, fw, fh);
        if iw <= 0.0 || ih <= 0.0 {
            assert_eq!(
                plan(&d, area, 0.0, c.crop, (iw as u32, ih as u32)),
                None,
                "case {i}"
            );
            continue;
        }
        let p = plan(&d, area, 0.0, c.crop, (iw as u32, ih as u32)).unwrap();
        on_pixels(&d, area, &p);
        assert!(p.exact && p.resample);
        // The visible part of the photo, in its own pixels.
        let (vx0, vy0) = (ex.max(0.0), ey.max(0.0));
        let (vx1, vy1) = ((ex + ew).min(fw), (ey + eh).min(fh));
        let (kx, ky) = (iw / ew, ih / eh);
        let one = |k: f64| k / s + 1e-9; // one device pixel, in source pixels
        assert!(
            (p.src.x - (vx0 - ex) * kx).abs() <= one(kx),
            "case {i}: x {p:?}"
        );
        assert!(
            (p.src.y - (vy0 - ey) * ky).abs() <= one(ky),
            "case {i}: y {p:?}"
        );
        assert!(
            (p.src.x + p.src.w - (vx1 - ex) * kx).abs() <= one(kx),
            "case {i}: right {p:?}"
        );
        assert!(
            (p.src.y + p.src.h - (vy1 - ey) * ky).abs() <= one(ky),
            "case {i}: bottom {p:?}"
        );
        assert!(
            p.src.x >= 0.0 && p.src.y >= 0.0 && p.src.x + p.src.w <= iw && p.src.y + p.src.h <= ih
        );
    }
}

#[test]
fn a_frame_off_the_pixel_grid_gets_a_layer_on_it() {
    // 300 DPI, a frame at odd millimetres.
    let d = device(300.0 / 25.4, 3.0, 610.0, 305.0);
    let area = rect(10.37, 5.11, 50.3, 33.3);
    let p = plan(&d, area, 0.0, crop(0.37, 0.61, 1.4), (6000, 4000)).unwrap();
    on_pixels(&d, area, &p);
    // It covers the frame: no gap at any edge.
    assert!(p.dst.x <= 0.0 && p.dst.y <= 0.0);
    assert!(p.dst.x + p.dst.w >= area.w && p.dst.y + p.dst.h >= area.h);
    // Same scale both ways: one resample, no stretch.
    let (sx, sy) = (p.src.w / f64::from(p.width), p.src.h / f64::from(p.height));
    assert!((sx - sy).abs() < 1e-9, "{sx} vs {sy}");
}

#[test]
fn bands_beside_a_small_photo_stay_empty() {
    let d = device(10.0, 0.0, 100.0, 100.0);
    let area = rect(0.0, 0.0, 100.0, 100.0);
    // A landscape photo fitted into a square frame at half zoom: bands on all sides.
    let p = plan(&d, area, 0.0, crop(0.5, 0.5, 0.5), (600, 400)).unwrap();
    let placed = photo_placement(600.0, 400.0, 100.0, 100.0, crop(0.5, 0.5, 0.5));
    assert!(
        p.dst.x >= placed.x - 0.05 && p.dst.x + p.dst.w <= placed.x + placed.w + 0.05,
        "{p:?}"
    );
    assert!(
        p.dst.y >= placed.y - 0.05 && p.dst.y + p.dst.h <= placed.y + placed.h + 0.05,
        "{p:?}"
    );
    assert_eq!((p.src.x, p.src.y), (0.0, 0.0));
    assert!(
        (p.src.w - 600.0).abs() < 1e-9 && (p.src.h - 400.0).abs() < 1e-9,
        "the whole photo"
    );
}

#[test]
fn only_what_is_on_the_spread_is_made() {
    let d = device(10.0, 3.0, 200.0, 100.0);
    let area = rect(-40.0, 80.0, 60.0, 60.0);
    let p = plan(&d, area, 0.0, Crop::default(), (3000, 3000)).unwrap();
    on_pixels(&d, area, &p);
    assert_eq!(
        (p.dst.x + area.x + 3.0) * 10.0,
        0.0,
        "starts at the left edge of the bleed"
    );
    assert!(
        ((p.dst.y + area.y + 3.0 + p.dst.h) * 10.0 - f64::from(d.height)).abs() < 1e-6,
        "ends at the bottom"
    );
    assert!(p.src.x > 0.0, "the part off the spread is not made");
    let gone = rect(500.0, 0.0, 10.0, 10.0);
    assert_eq!(plan(&d, gone, 0.0, Crop::default(), (100, 100)), None);
}

#[test]
fn rotated_frames_get_at_most_twice_the_print_resolution() {
    let d = device(300.0 / 25.4, 3.0, 610.0, 305.0);
    let area = rect(100.0, 50.0, 50.0, 33.0);
    let big = plan(&d, area, 10.0, Crop::default(), (6000, 4000)).unwrap();
    assert!(!big.exact && big.resample);
    let target = 50.0 * d.px_per_mm;
    assert_eq!(big.width, (2.0 * target).ceil() as u32);
    assert_eq!(
        big.dst,
        Area {
            x: 0.0,
            y: 0.0,
            w: 50.0,
            h: 33.0
        }
    );

    // A small photo is copied as it is; the draw is its only resample.
    let small = plan(&d, area, -90.0, crop(0.3, 0.5, 1.2), (900, 600)).unwrap();
    assert!(!small.exact && !small.resample);
    assert_eq!(small.src.x.fract(), 0.0);
    assert_eq!(
        (f64::from(small.width), f64::from(small.height)),
        (small.src.w, small.src.h)
    );
    assert!(
        small.dst.x <= 0.0 && small.dst.y <= 0.0,
        "covers the frame: {small:?}"
    );
    assert!(small.dst.x + small.dst.w >= 50.0 && small.dst.y + small.dst.h >= 33.0);
    // A whole turn is no turn.
    assert!(
        plan(&d, area, 360.0, Crop::default(), (6000, 4000))
            .unwrap()
            .exact
    );
}

#[test]
fn effective_resolution_counts_the_crop() {
    let area = rect(0.0, 0.0, 254.0, 254.0 * 4000.0 / 6000.0);
    assert!((effective_ppi(area, Crop::default(), (6000, 4000)) - 600.0).abs() < 1e-6);
    assert!((effective_ppi(area, crop(0.5, 0.5, 2.0), (6000, 4000)) - 300.0).abs() < 1e-6);
}

#[test]
fn nothing_to_plan_for_empty_sizes() {
    let d = device(10.0, 0.0, 100.0, 100.0);
    assert_eq!(
        plan(
            &d,
            rect(0.0, 0.0, 0.0, 10.0),
            0.0,
            Crop::default(),
            (10, 10)
        ),
        None
    );
    assert_eq!(
        plan(
            &d,
            rect(0.0, 0.0, 10.0, 10.0),
            0.0,
            Crop::default(),
            (0, 10)
        ),
        None
    );
}
