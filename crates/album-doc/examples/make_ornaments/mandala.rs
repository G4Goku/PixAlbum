//! The mandala pack: round motifs on a 100 × 100 box, centred.

use std::f64::consts::{PI, TAU};

use crate::geom::{Art, Contour, Seg, around, circle, petal, polar, ring, rotate, star};

const C: (f64, f64) = (50.0, 50.0);

/// Two rings of outlined petals, a ring of dots, a banded centre.
pub fn lotus() -> String {
    let mut art = Art::default();
    for a in around(16, 0.0) {
        petal(
            &mut art,
            polar(C, 29.0, a),
            polar(C, 47.5, a),
            9.0,
            0.35,
            1.1,
        );
    }
    for a in around(16, PI / 16.0) {
        art.solid(circle(polar(C, 44.5, a), 1.3));
    }
    for a in around(8, PI / 8.0) {
        petal(
            &mut art,
            polar(C, 12.0, a),
            polar(C, 32.0, a),
            13.0,
            0.45,
            1.2,
        );
    }
    ring(&mut art, C, 12.8, 11.4);
    ring(&mut art, C, 8.0, 5.6);
    art.solid(circle(C, 3.2));
    art.d()
}

/// Long and short rays, rounded petals, a ring and a banded centre.
pub fn sun() -> String {
    let mut art = Art::default();
    for (i, a) in around(24, 0.0).enumerate() {
        let tip = if i % 2 == 0 { 49.0 } else { 42.0 };
        let da = 1.9 / 30.0;
        art.solid(Contour::polygon(&[
            polar(C, 29.5, a - da),
            polar(C, tip, a),
            polar(C, 29.5, a + da),
        ]));
    }
    ring(&mut art, C, 30.0, 28.4);
    for a in around(12, PI / 12.0) {
        petal(
            &mut art,
            polar(C, 13.5, a),
            polar(C, 28.0, a),
            8.5,
            0.6,
            1.0,
        );
    }
    ring(&mut art, C, 11.0, 9.4);
    ring(&mut art, C, 7.2, 5.4);
    art.solid(circle(C, 3.4));
    art.d()
}

/// Two banded eight-point stars, turned against each other, dots at the tips.
pub fn star_rangoli() -> String {
    let mut art = Art::default();
    let band = |art: &mut Art, outer: f64, inner: f64, turn: f64, k: f64| {
        art.solid(star(C, 8, outer, inner, turn));
        art.hole(star(C, 8, outer * k, inner * k, turn));
    };
    band(&mut art, 44.0, 29.0, 0.0, 0.86);
    band(&mut art, 31.0, 19.0, PI / 8.0, 0.8);
    band(&mut art, 18.0, 11.5, 0.0, 0.74);
    for a in around(8, 0.0) {
        art.solid(circle(polar(C, 48.0, a), 1.6));
    }
    for a in around(8, PI / 8.0) {
        art.solid(circle(polar(C, 34.0, a), 1.2));
    }
    ring(&mut art, C, 7.5, 6.0);
    art.solid(circle(C, 3.6));
    art.d()
}

/// One paisley with its head at the origin (radius about 1) and its tail curling up and right.
fn paisley() -> (Contour, Contour, Contour) {
    let body = Contour {
        start: (1.05, -2.45),
        segs: vec![
            Seg::C((1.75, -1.25), (1.45, 0.95), (0.0, 1.0)),
            Seg::C((-1.2, 1.02), (-1.35, -0.45), (-0.6, -0.95)),
            Seg::C((0.05, -1.35), (0.6, -1.6), (1.05, -2.45)),
        ],
    };
    let hole = body.map(&|(x, y)| (0.05 + (x - 0.05) * 0.66, 0.05 + (y - 0.05) * 0.66));
    let dot = circle((0.0, 0.18), 0.28);
    (body, hole, dot)
}

/// Six paisleys round a ring, a six-petal flower inside, a ring of dots outside.
pub fn paisley_ring() -> String {
    let mut art = Art::default();
    let (body, hole, dot) = paisley();
    for a in around(6, 0.0) {
        let head = polar(C, 31.0, a);
        // The tail leans clockwise round the ring.
        let place = move |(x, y): (f64, f64)| {
            let p = (head.0 + x * 6.8, head.1 + y * 6.8);
            rotate(p, head, a + 0.5)
        };
        art.solid(body.map(&place))
            .hole(hole.map(&place))
            .solid(dot.map(&place));
    }
    ring(&mut art, C, 19.5, 17.8);
    for a in around(6, 0.0) {
        petal(&mut art, polar(C, 3.0, a), polar(C, 14.5, a), 7.0, 0.4, 0.9);
    }
    art.solid(circle(C, 2.6));
    for a in around(24, TAU / 48.0) {
        art.solid(circle(polar(C, 46.5, a), 1.15));
    }
    art.d()
}
