//! The film pack: strips, one tile each in mm, repeated along the box by the renderers.

use crate::geom::{Art, rrect};

/// 35 mm perforations: 1.98 mm along the film, 2.8 mm across, every 4.75 mm.
const PITCH: f64 = 4.75;
const HOLE_W: f64 = 1.98;
const HOLE_H: f64 = 2.8;

fn hole(x: f64, y: f64) -> crate::geom::Contour {
    rrect(x + (PITCH - HOLE_W) / 2.0, y, HOLE_W, HOLE_H, 0.45)
}

/// One frame of 35 mm film: eight perforations each edge round a 36 × 24 window.
pub fn film_35mm() -> String {
    let mut art = Art::default();
    art.solid(rrect(0.0, 0.0, 8.0 * PITCH, 35.0, 0.0));
    for i in 0..8 {
        let x = i as f64 * PITCH;
        art.hole(hole(x, 2.0)).hole(hole(x, 35.0 - 2.0 - HOLE_H));
    }
    art.hole(rrect(1.0, 5.5, 36.0, 24.0, 1.1));
    art.d()
}

/// One perforation on a film edge.
pub fn sprocket_edge() -> String {
    let mut art = Art::default();
    art.solid(rrect(0.0, 0.0, PITCH, 6.0, 0.0));
    art.hole(hole(0.0, 1.6));
    art.d()
}

/// A double rule with edge marks between, like the print along a film's edge.
pub fn frame_rule() -> String {
    let mut art = Art::default();
    art.solid(rrect(0.0, 0.5, 24.0, 0.6, 0.0));
    art.solid(rrect(0.0, 4.9, 24.0, 0.6, 0.0));
    art.solid(rrect(3.0, 2.5, 6.5, 1.0, 0.2));
    art.solid(rrect(12.0, 2.5, 1.0, 1.0, 0.2));
    art.solid(rrect(14.5, 2.5, 1.0, 1.0, 0.2));
    art.solid(rrect(17.0, 2.5, 3.0, 1.0, 0.2));
    art.d()
}
