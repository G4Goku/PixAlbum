//! Ornaments: the catalogue's art as a path in a shape's box. Art is fitted, keeping its
//! proportions, centred; a strip repeats its tile along the box's width, stretched to end
//! exactly. The path data is our generator's subset of SVG (absolute M, L, C and Z), read here
//! and in `packages/renderer/src/ornaments.ts` the same way, into one path filled non-zero.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use album_doc::{Ornament, OrnamentKind, strip_tiles};
use skia_safe::{Path, PathBuilder};

/// A path command with absolute coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cmd {
    Move(f64, f64),
    Line(f64, f64),
    Cubic([f64; 6]),
    Close,
}

/// Reads path data of M, L, C and Z with space-separated numbers. Anything else ends it.
pub fn parse(d: &str) -> Vec<Cmd> {
    let spaced: String = d
        .chars()
        .flat_map(|c| {
            if c.is_ascii_alphabetic() {
                vec![' ', c, ' ']
            } else {
                vec![c]
            }
        })
        .collect();
    let mut words = spaced.split_whitespace().peekable();
    let mut out = Vec::new();
    while let Some(w) = words.next() {
        let mut nums = |n: usize| -> Option<Vec<f64>> {
            (0..n)
                .map(|_| words.next().and_then(|v| v.parse().ok()))
                .collect()
        };
        let cmd = match w {
            "M" => nums(2).map(|v| Cmd::Move(v[0], v[1])),
            "L" => nums(2).map(|v| Cmd::Line(v[0], v[1])),
            "C" => nums(6).map(|v| Cmd::Cubic([v[0], v[1], v[2], v[3], v[4], v[5]])),
            "Z" => Some(Cmd::Close),
            _ => None,
        };
        match cmd {
            Some(c) => out.push(c),
            None => break,
        }
    }
    out
}

thread_local! {
    static PARSED: RefCell<HashMap<String, Rc<Vec<Cmd>>>> = RefCell::new(HashMap::new());
}

fn commands(o: &Ornament) -> Rc<Vec<Cmd>> {
    PARSED.with(|cache| {
        cache
            .borrow_mut()
            .entry(o.id.clone())
            .or_insert_with(|| Rc::new(parse(&o.d)))
            .clone()
    })
}

/// Where the art's view maps into a `w × h` box: per copy, (scale x, scale y, offset x, offset y).
pub fn placements(o: &Ornament, w: f64, h: f64) -> Vec<[f64; 4]> {
    let [vw, vh] = o.view;
    match o.kind {
        OrnamentKind::Art => {
            let s = (w / vw).min(h / vh);
            vec![[s, s, (w - vw * s) / 2.0, (h - vh * s) / 2.0]]
        }
        OrnamentKind::Strip => {
            let n = strip_tiles(o.view, w, h);
            let sx = w / (f64::from(n) * vw);
            let sy = h / vh;
            (0..n)
                .map(|i| [sx, sy, f64::from(i) * vw * sx, 0.0])
                .collect()
        }
    }
}

/// The ornament's path in a `w × h` box at the origin.
pub fn ornament_path(o: &Ornament, w: f32, h: f32) -> Path {
    let cmds = commands(o);
    let mut b = PathBuilder::new();
    for [sx, sy, ox, oy] in placements(o, f64::from(w), f64::from(h)) {
        let at = |x: f64, y: f64| ((ox + x * sx) as f32, (oy + y * sy) as f32);
        for c in cmds.iter() {
            match *c {
                Cmd::Move(x, y) => {
                    b.move_to(at(x, y));
                }
                Cmd::Line(x, y) => {
                    b.line_to(at(x, y));
                }
                Cmd::Cubic([ax, ay, bx, by, x, y]) => {
                    b.cubic_to(at(ax, ay), at(bx, by), at(x, y));
                }
                Cmd::Close => {
                    b.close();
                }
            }
        }
    }
    b.detach()
}

#[cfg(test)]
#[path = "ornament_tests.rs"]
mod tests;
