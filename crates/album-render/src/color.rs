//! `#RRGGBB` colours to Skia colours; same rules as `packages/renderer/src/color.ts`.

use skia_safe::Color4f;

/// Parses `#RRGGBB` (already checked by album-doc); anything else is black.
pub fn rgb(hex: &str) -> [u8; 3] {
    let h = hex.strip_prefix('#').unwrap_or(hex);
    let byte = |i: usize| {
        h.get(i..i + 2)
            .and_then(|s| u8::from_str_radix(s, 16).ok())
            .unwrap_or(0)
    };
    if h.len() == 6 {
        [byte(0), byte(2), byte(4)]
    } else {
        [0, 0, 0]
    }
}

/// The colour with alpha `a` (0–1), as floats 0–1.
pub fn color4f(hex: &str, a: f32) -> Color4f {
    let [r, g, b] = rgb(hex);
    Color4f::new(
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
        a,
    )
}
