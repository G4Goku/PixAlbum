//! Closed contours of lines and cubic Béziers, the shapes the ornaments are built from, and their
//! SVG path data. An ornament is filled non-zero: solids wind one way, holes the other, so
//! overlapping solids join and a hole only cuts its own solid.

use std::f64::consts::{PI, TAU};
use std::fmt::Write as _;

pub type P = (f64, f64);

#[derive(Clone)]
pub enum Seg {
    L(P),
    C(P, P, P),
}

/// A closed contour: from `start` through each segment, then a straight line back.
#[derive(Clone)]
pub struct Contour {
    pub start: P,
    pub segs: Vec<Seg>,
}

impl Contour {
    pub fn polygon(points: &[P]) -> Contour {
        Contour {
            start: points[0],
            segs: points[1..].iter().map(|&p| Seg::L(p)).collect(),
        }
    }

    pub fn map(&self, f: &dyn Fn(P) -> P) -> Contour {
        Contour {
            start: f(self.start),
            segs: self
                .segs
                .iter()
                .map(|s| match *s {
                    Seg::L(p) => Seg::L(f(p)),
                    Seg::C(a, b, p) => Seg::C(f(a), f(b), f(p)),
                })
                .collect(),
        }
    }

    /// Points along the contour, for its winding.
    fn samples(&self) -> Vec<P> {
        let mut out = vec![self.start];
        let mut at = self.start;
        for s in &self.segs {
            match *s {
                Seg::L(p) => {
                    out.push(p);
                    at = p;
                }
                Seg::C(a, b, p) => {
                    for i in 1..=8 {
                        out.push(cubic(at, a, b, p, i as f64 / 8.0));
                    }
                    at = p;
                }
            }
        }
        out
    }

    /// Twice the signed area (positive: clockwise on screen, y down).
    fn area(&self) -> f64 {
        let pts = self.samples();
        (0..pts.len())
            .map(|i| {
                let (a, b) = (pts[i], pts[(i + 1) % pts.len()]);
                a.0 * b.1 - b.0 * a.1
            })
            .sum()
    }

    fn reversed(&self) -> Contour {
        let mut nodes = vec![self.start];
        for s in &self.segs {
            nodes.push(match *s {
                Seg::L(p) | Seg::C(_, _, p) => p,
            });
        }
        let n = self.segs.len();
        let segs = (0..n)
            .rev()
            .map(|i| match self.segs[i] {
                Seg::L(_) => Seg::L(nodes[i]),
                Seg::C(a, b, _) => Seg::C(b, a, nodes[i]),
            })
            .collect();
        Contour {
            start: nodes[n],
            segs,
        }
    }

    fn wound(self, clockwise: bool) -> Contour {
        if (self.area() > 0.0) == clockwise {
            self
        } else {
            self.reversed()
        }
    }

    fn svg(&self, out: &mut String) {
        write!(out, "M{} {}", num(self.start.0), num(self.start.1)).unwrap();
        for s in &self.segs {
            match *s {
                Seg::L(p) => write!(out, "L{} {}", num(p.0), num(p.1)),
                Seg::C(a, b, p) => write!(
                    out,
                    "C{} {} {} {} {} {}",
                    num(a.0),
                    num(a.1),
                    num(b.0),
                    num(b.1),
                    num(p.0),
                    num(p.1)
                ),
            }
            .unwrap();
        }
        out.push('Z');
    }
}

/// A number with at most two decimals and no trailing zeros.
fn num(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

pub fn cubic(p0: P, a: P, b: P, p1: P, t: f64) -> P {
    let u = 1.0 - t;
    let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    (
        w0 * p0.0 + w1 * a.0 + w2 * b.0 + w3 * p1.0,
        w0 * p0.1 + w1 * a.1 + w2 * b.1 + w3 * p1.1,
    )
}

/// Solids and holes, written as one path.
#[derive(Default)]
pub struct Art {
    solids: Vec<Contour>,
    holes: Vec<Contour>,
}

impl Art {
    pub fn solid(&mut self, c: Contour) -> &mut Self {
        self.solids.push(c);
        self
    }

    pub fn hole(&mut self, c: Contour) -> &mut Self {
        self.holes.push(c);
        self
    }

    /// Another art's contours, mapped (a mirror keeps solids solid).
    pub fn add(&mut self, other: &Art, f: &dyn Fn(P) -> P) -> &mut Self {
        self.solids.extend(other.solids.iter().map(|c| c.map(f)));
        self.holes.extend(other.holes.iter().map(|c| c.map(f)));
        self
    }

    pub fn d(&self) -> String {
        let mut out = String::new();
        for c in &self.solids {
            c.clone().wound(true).svg(&mut out);
        }
        for c in &self.holes {
            c.clone().wound(false).svg(&mut out);
        }
        out
    }
}

/// A circle of four cubics.
pub fn circle(c: P, r: f64) -> Contour {
    let k = 0.552_284_75 * r;
    let (x, y) = c;
    Contour {
        start: (x + r, y),
        segs: vec![
            Seg::C((x + r, y + k), (x + k, y + r), (x, y + r)),
            Seg::C((x - k, y + r), (x - r, y + k), (x - r, y)),
            Seg::C((x - r, y - k), (x - k, y - r), (x, y - r)),
            Seg::C((x + k, y - r), (x + r, y - k), (x + r, y)),
        ],
    }
}

/// A ring: a disc with a round hole.
pub fn ring(art: &mut Art, c: P, outer: f64, inner: f64) {
    art.solid(circle(c, outer)).hole(circle(c, inner));
}

/// A rectangle with round corners of radius `r`.
pub fn rrect(x: f64, y: f64, w: f64, h: f64, r: f64) -> Contour {
    let r = r.min(w / 2.0).min(h / 2.0);
    let k = (1.0 - 0.552_284_75) * r;
    let (x1, y1) = (x + w, y + h);
    Contour {
        start: (x + r, y),
        segs: vec![
            Seg::L((x1 - r, y)),
            Seg::C((x1 - k, y), (x1, y + k), (x1, y + r)),
            Seg::L((x1, y1 - r)),
            Seg::C((x1, y1 - k), (x1 - k, y1), (x1 - r, y1)),
            Seg::L((x + r, y1)),
            Seg::C((x + k, y1), (x, y1 - k), (x, y1 - r)),
            Seg::L((x, y + r)),
            Seg::C((x, y + k), (x + k, y), (x + r, y)),
        ],
    }
}

/// A lens from `base` to `tip`, `width` across at its widest; `round` (0..1) moves the widest
/// point towards the base, for petals and leaves.
pub fn lens(base: P, tip: P, width: f64, round: f64) -> Contour {
    let (dx, dy) = (tip.0 - base.0, tip.1 - base.1);
    let len = dx.hypot(dy);
    let (ux, uy) = (dx / len, dy / len);
    let at = |u: f64, v: f64| (base.0 + ux * u - uy * v, base.1 + uy * u + ux * v);
    let w = width * 0.66;
    let (a, b) = (len * (0.25 - 0.2 * round), len * (0.75 - 0.2 * round));
    Contour {
        start: base,
        segs: vec![
            Seg::C(at(a, w), at(b, w), tip),
            Seg::C(at(b, -w), at(a, -w), base),
        ],
    }
}

/// A lens with a lens-shaped hole: an outlined petal or leaf.
pub fn petal(art: &mut Art, base: P, tip: P, width: f64, round: f64, line: f64) {
    let (dx, dy) = (tip.0 - base.0, tip.1 - base.1);
    let len = dx.hypot(dy);
    let (ux, uy) = (dx / len, dy / len);
    let inset = (line * 2.2).min(len * 0.3);
    let b = (base.0 + ux * inset, base.1 + uy * inset);
    let t = (tip.0 - ux * inset * 1.3, tip.1 - uy * inset * 1.3);
    art.solid(lens(base, tip, width, round));
    if width > line * 3.0 {
        art.hole(lens(b, t, width - line * 2.4, round));
    }
}

/// A band of `width(t)` along `curve(t)`, t from 0 to 1: stems, rays, scrolls. A width of 0 at
/// an end makes it pointed.
pub fn ribbon(curve: &dyn Fn(f64) -> P, width: &dyn Fn(f64) -> f64, steps: usize) -> Contour {
    let mut left = Vec::with_capacity(steps + 1);
    let mut right = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f64 / steps as f64;
        let (p, e) = (curve(t), 1e-4);
        let (a, b) = (curve((t - e).max(0.0)), curve((t + e).min(1.0)));
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = dx.hypot(dy).max(1e-9);
        let (nx, ny) = (-dy / len, dx / len);
        let hw = width(t) / 2.0;
        left.push((p.0 + nx * hw, p.1 + ny * hw));
        right.push((p.0 - nx * hw, p.1 - ny * hw));
    }
    right.reverse();
    left.extend(right);
    Contour::polygon(&left)
}

/// A star of `n` points from radius `inner` to `outer`, the first point at `turn` (radians,
/// 0 = up).
pub fn star(c: P, n: usize, outer: f64, inner: f64, turn: f64) -> Contour {
    let pts: Vec<P> = (0..2 * n)
        .map(|i| {
            let r = if i % 2 == 0 { outer } else { inner };
            polar(c, r, turn + PI * i as f64 / n as f64)
        })
        .collect();
    Contour::polygon(&pts)
}

/// The point at radius `r` and angle `a` (radians, 0 = up, clockwise on screen).
pub fn polar(c: P, r: f64, a: f64) -> P {
    (c.0 + r * a.sin(), c.1 - r * a.cos())
}

/// `n` angles evenly round a circle from `start`.
pub fn around(n: usize, start: f64) -> impl Iterator<Item = f64> {
    (0..n).map(move |i| start + TAU * i as f64 / n as f64)
}

/// Rotates `p` by `a` radians about `c` (clockwise on screen).
pub fn rotate(p: P, c: P, a: f64) -> P {
    let (s, k) = a.sin_cos();
    let (x, y) = (p.0 - c.0, p.1 - c.1);
    (c.0 + x * k - y * s, c.1 + x * s + y * k)
}

/// A lead curve that runs on into a spiral: `lead(u)` for the first part, then a curl of radius
/// `r` (shrinking) for `turns`, starting along the lead's end tangent. `side` 1 curls clockwise
/// on screen (down from a lead going right), -1 the other way.
pub fn curl(lead: impl Fn(f64) -> P + 'static, r: f64, turns: f64, side: f64) -> impl Fn(f64) -> P {
    let end = lead(1.0);
    let before = lead(1.0 - 1e-4);
    let (dx, dy) = (end.0 - before.0, end.1 - before.1);
    let len = dx.hypot(dy);
    let (tx, ty) = (dx / len, dy / len);
    let centre = (end.0 - ty * side * r, end.1 + tx * side * r);
    let a0 = (end.1 - centre.1).atan2(end.0 - centre.0);
    // The lead's share of t, by length (the spiral is about 2/3 as long as its full circle).
    let lead_len: f64 = (0..32)
        .map(|i| {
            let (a, b) = (lead(i as f64 / 32.0), lead((i + 1) as f64 / 32.0));
            (b.0 - a.0).hypot(b.1 - a.1)
        })
        .sum();
    let spiral_len = r * turns * TAU * 0.68;
    let k = lead_len / (lead_len + spiral_len);
    move |t: f64| {
        if t <= k {
            lead(t / k)
        } else {
            let s = (t - k) / (1.0 - k);
            let a = a0 + side * s * turns * TAU;
            let rr = r * (1.0 - 0.65 * s);
            (centre.0 + rr * a.cos(), centre.1 + rr * a.sin())
        }
    }
}
