//! Helpers shared by this crate's tests.

use crate::model::{Album, Element, NewAlbum, Rect, Shape, ShapeKind, Spread};
use crate::preset::builtin_presets;

/// An album of `n` blank spreads; spread 1 holds a line, so copies must renew element ids.
pub(crate) fn album(n: u32) -> Album {
    let spec = NewAlbum {
        name: "Anu & Rahul".into(),
        event: "wedding-kerala".into(),
        style: "minimal-classic".into(),
        preset: builtin_presets()[3].clone(),
        spreads: n,
    };
    let mut album = Album::new("a1".into(), spec, 0.0).unwrap();
    let id = album.take_id();
    album.spreads[0].elements.push(Element::Shape(Shape {
        id,
        rect: Rect {
            x: 1.0,
            y: 1.0,
            w: 10.0,
            h: 0.0,
        },
        rotation: 0.0,
        shape: ShapeKind::Line,
        fill: None,
        stroke: None,
    }));
    album
}

/// What the user sees: everything but the id counter and bookkeeping.
pub(crate) fn content(a: &Album) -> (String, String, Vec<Spread>) {
    (a.name.clone(), a.style.clone(), a.spreads.clone())
}

/// A small xorshift generator: seeded, repeatable, no dependency.
pub(crate) struct Rng(u64);

impl Rng {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    pub(crate) fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n.max(1) as u64) as usize
    }
}
