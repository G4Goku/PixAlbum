//! The floral pack: two corners (each the same either side of its diagonal, so a quarter turn
//! fits the next corner), two dividers and a wreath.

use std::f64::consts::PI;

use crate::geom::{Art, around, circle, curl, lens, petal, polar, ribbon};

/// A stem along the top edge with leaves either side, curling down at its end.
fn vine_half() -> Art {
    let mut art = Art::default();
    // The wave ends level, so the curl runs on from it.
    let stem = |t: f64| (16.0 + 72.0 * t, 10.0 + 3.0 * (t * PI * 2.5).sin());
    let whole = curl(stem, 4.4, 0.9, 1.0);
    art.solid(ribbon(&whole, &|t| 1.9 - 1.5 * t, 96));
    for (i, t) in [0.14, 0.3, 0.46, 0.62, 0.78].into_iter().enumerate() {
        let base = stem(t);
        let next = stem(t + 0.01);
        let along = (next.1 - base.1).atan2(next.0 - base.0);
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let a = along + side * 0.9;
        let len = 13.0 - 1.4 * i as f64;
        let tip = (base.0 + len * a.cos(), base.1 + len * a.sin());
        art.solid(lens(base, tip, 5.4 - 0.4 * i as f64, 0.3));
        // The midrib.
        let mid = |k: f64| (base.0 + (tip.0 - base.0) * k, base.1 + (tip.1 - base.1) * k);
        art.hole(lens(mid(0.18), mid(0.82), 0.7, 0.5));
        let berry = (base.0 + 3.5, base.1 - side * 4.8);
        if i % 2 == 1 {
            art.solid(circle(berry, 1.1));
        }
    }
    art
}

/// A vine along both edges from a six-petal flower in the corner.
pub fn vine_corner() -> String {
    let half = vine_half();
    let mut art = Art::default();
    art.add(&half, &|p| p).add(&half, &|(x, y)| (y, x));
    let c = (12.0, 12.0);
    for a in around(6, PI / 4.0) {
        petal(&mut art, c, polar(c, 10.0, a), 5.0, 0.4, 0.8);
    }
    art.solid(circle(c, 2.4));
    art.d()
}

/// A fern frond along the top edge, its leaflets shrinking to the tip.
fn fern_half() -> Art {
    let mut art = Art::default();
    let rachis = |t: f64| (8.0 + 86.0 * t, 9.0 + 2.0 * t * t);
    art.solid(ribbon(&rachis, &|t| 1.5 * (1.0 - t) + 0.25, 40));
    let n = 18;
    for i in 0..n {
        let t = 0.06 + 0.9 * i as f64 / n as f64;
        let base = rachis(t);
        let len = 9.0 * (1.0 - t) + 2.2;
        for side in [-1.0, 1.0] {
            let a: f64 = side * 0.95;
            let tip = (base.0 + len * a.cos(), base.1 + len * a.sin());
            art.solid(lens(base, tip, len * 0.34, 0.25));
        }
    }
    art.solid(circle(rachis(1.0), 0.9));
    art
}

/// Two fern fronds along the edges from a dot in the corner.
pub fn fern_corner() -> String {
    let half = fern_half();
    let mut art = Art::default();
    art.add(&half, &|p| p).add(&half, &|(x, y)| (y, x));
    art.solid(circle((8.5, 8.5), 3.0));
    art.d()
}

/// The right half of the scroll divider, from the centre at x = 100 on a 200 × 30 box.
fn scroll_half() -> Art {
    let mut art = Art::default();
    let y = 15.0;
    // A main curve that rises a little, then curls up and back.
    let main = curl(
        move |u: f64| (107.0 + 39.0 * u, y - 1.6 * (PI * u).sin().powi(2)),
        5.0,
        0.85,
        -1.0,
    );
    art.solid(ribbon(&main, &|t| 1.6 - 1.25 * t, 72));
    // A smaller curl dropping from it near the centre.
    let low = curl(
        move |u: f64| (113.0 + 13.0 * u, y + 2.6 * u * u),
        3.2,
        0.8,
        1.0,
    );
    art.solid(ribbon(&low, &|t| 1.0 - 0.8 * t, 48));
    // A thin tail on from the main curve to a dot.
    let tail = move |t: f64| (141.0 + 50.0 * t, y - 0.35 * (1.0 - t));
    art.solid(ribbon(&tail, &|t| 1.0 * (1.0 - t) + 0.08, 12));
    art.solid(circle((195.0, y), 1.4));
    art
}

/// Scrolls either side of an outlined diamond.
pub fn scroll_divider() -> String {
    let half = scroll_half();
    let mut art = Art::default();
    art.add(&half, &|p| p).add(&half, &|(x, y)| (200.0 - x, y));
    let c = (100.0, 15.0);
    let diamond = |r: f64| {
        crate::geom::Contour::polygon(&[
            (c.0, c.1 - r),
            (c.0 + r, c.1),
            (c.0, c.1 + r),
            (c.0 - r, c.1),
        ])
    };
    art.solid(diamond(6.5))
        .hole(diamond(4.3))
        .solid(diamond(2.0));
    art.d()
}

/// The right half of the leaf divider on a 200 × 24 box.
fn leaf_half() -> Art {
    let mut art = Art::default();
    let y = 12.0;
    let stem = |t: f64| (106.0 + 76.0 * t, y);
    art.solid(ribbon(&stem, &|t| 1.0 * (1.0 - t) + 0.25, 8));
    for i in 0..6 {
        let x = 112.0 + 12.0 * i as f64;
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let len = 10.0 - 0.7 * i as f64;
        let a: f64 = side * 0.6;
        let tip = (x + len * a.cos(), y + len * a.sin());
        art.solid(lens((x, y), tip, len * 0.42, 0.3));
    }
    art.solid(circle((185.0, y), 1.2));
    art
}

/// Leaves along a stem either side of a three-petal bud.
pub fn leaf_divider() -> String {
    let half = leaf_half();
    let mut art = Art::default();
    art.add(&half, &|p| p).add(&half, &|(x, y)| (200.0 - x, y));
    let c = (100.0, 13.5);
    for a in [-0.75, 0.0, 0.75] {
        petal(&mut art, c, polar(c, 9.5, a), 5.2, 0.45, 0.8);
    }
    art.solid(circle((100.0, 15.0), 1.6));
    art.d()
}

/// Two leafy branches round a circle, from a crossing at the bottom to a gap at the top.
pub fn leaf_wreath() -> String {
    let mut art = Art::default();
    let c = (50.0, 50.0);
    let r = 38.0;
    for side in [-1.0, 1.0] {
        // From just past the bottom, round the side, to short of the top.
        let at = move |t: f64| polar(c, r, PI - side * (-0.18 + t * (PI - 0.55)));
        art.solid(ribbon(&at, &|t| 1.4 * (1.0 - t) + 0.35, 64));
        for i in 0..9 {
            let t = 0.08 + 0.1 * i as f64;
            let base = at(t);
            let ahead = at(t + 0.01);
            let along = (ahead.1 - base.1).atan2(ahead.0 - base.0);
            let len = 9.0 - 0.35 * i as f64;
            for out in [-1.0, 1.0] {
                let a = along + out * 0.55;
                let tip = (base.0 + len * a.cos(), base.1 + len * a.sin());
                art.solid(lens(base, tip, len * 0.42, 0.3));
            }
            if i % 3 == 1 {
                let n = (base.0 - c.0, base.1 - c.1);
                let k = (r + 6.5) / r;
                art.solid(circle((c.0 + n.0 * k, c.1 + n.1 * k), 1.1));
            }
        }
    }
    art.d()
}
