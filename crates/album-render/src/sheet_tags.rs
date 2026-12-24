//! What a contact sheet tags on a spread, for Claude Code to act on: each photo frame's photo
//! id (with its print resolution when preflight would warn about it), empty frames, and text
//! boxes numbered as the `text sN N` op counts them, just before their first line. Positions
//! are in the spread's millimetres.

use album_doc::{Album, Element, TextAlign, TextBox};

use crate::placement::photo_placement;
use crate::text::MM_PER_PT;

/// Preflight warns below this share of the print DPI (`album_export::preflight`).
pub const SOFT_SHARE: f64 = 2.0 / 3.0;
/// About how wide a character is, as a share of the type size.
const CHAR_WIDTH: f64 = 0.5;

/// What the sheet needs from the caller to tag photos.
pub struct Tags<'a> {
    /// A photo's tag, e.g. `p0012`.
    pub photo: &'a dyn Fn(u32) -> String,
    /// A photo's upright size in pixels, when known.
    pub size: &'a dyn Fn(u32) -> Option<(u32, u32)>,
}

/// One tag: its text, the point it hangs from (mm, trim origin) and whether it warns. A tag
/// sits just inside and below the point, or with `before` just to its left (beside text).
#[derive(Debug, Clone, PartialEq)]
pub struct SheetTag {
    pub text: String,
    pub at_mm: (f64, f64),
    pub warn: bool,
    pub before: bool,
}

/// The tags of spread `index` (0-based), in element order.
pub fn spread_tags(album: &Album, index: usize, tags: &Tags) -> Vec<SheetTag> {
    let Some(spread) = album.spreads.get(index) else {
        return Vec::new();
    };
    let soft = f64::from(album.preset.dpi) * SOFT_SHARE;
    let mut out = Vec::new();
    let mut texts = 0;
    for e in &spread.elements {
        match e {
            Element::Photo(f) if !f.hidden => {
                let at = corner(f.rect.x, f.rect.y, f.rect.w, f.rect.h, f.rotation);
                let Some(photo) = &f.photo else {
                    out.push(tag("empty".into(), at, false, false));
                    continue;
                };
                let name = (tags.photo)(photo.id);
                let ppi = (tags.size)(photo.id).map(|(w, h)| ppi(w, h, f.rect, f.crop));
                match ppi.filter(|&p| p > 0.0 && p < soft - 1e-6) {
                    Some(p) => out.push(tag(format!("{name} {p:.0}ppi"), at, true, false)),
                    None => out.push(tag(name, at, false, false)),
                }
            }
            // Numbered as `text sN N` counts them: unlocked boxes, hidden ones too.
            Element::Text(t) if !t.locked => {
                texts += 1;
                if !t.hidden {
                    out.push(tag(format!("t{texts}"), text_start(t), false, true));
                }
            }
            _ => {}
        }
    }
    out
}

fn tag(text: String, at_mm: (f64, f64), warn: bool, before: bool) -> SheetTag {
    SheetTag {
        text,
        at_mm,
        warn,
        before,
    }
}

/// About where a box's first line starts: its widest line, estimated from the type size and
/// letter spacing, set as the box aligns it. Turned boxes take their bounding box's corner.
fn text_start(t: &TextBox) -> (f64, f64) {
    let r = t.rect;
    if t.rotation.rem_euclid(360.0) != 0.0 {
        return corner(r.x, r.y, r.w, r.h, t.rotation);
    }
    let chars = t.text.lines().map(|l| l.chars().count()).max().unwrap_or(0);
    let per_char = (t.size_pt * CHAR_WIDTH + t.letter_spacing) * MM_PER_PT;
    let width = (chars as f64 * per_char).min(r.w);
    let x = match t.align {
        TextAlign::Left => r.x,
        TextAlign::Center => r.x + (r.w - width) / 2.0,
        TextAlign::Right => r.x + r.w - width,
    };
    (x, r.y)
}

/// Upright source pixels per inch of print, the lower of the two axes (as
/// `album_export::effective_ppi`).
fn ppi(iw: u32, ih: u32, frame: album_doc::Rect, crop: album_doc::Crop) -> f64 {
    let (iw, ih) = (f64::from(iw), f64::from(ih));
    let p = photo_placement(iw, ih, frame.w, frame.h, crop);
    if p.w <= 0.0 || p.h <= 0.0 {
        return 0.0;
    }
    (iw / p.w).min(ih / p.h) * 25.4
}

/// The top-left of a rectangle's bounding box once turned `degrees` about its centre.
pub(crate) fn corner(x: f64, y: f64, w: f64, h: f64, degrees: f64) -> (f64, f64) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let half_w = (w * cos.abs() + h * sin.abs()) / 2.0;
    let half_h = (w * sin.abs() + h * cos.abs()) / 2.0;
    (x + w / 2.0 - half_w, y + h / 2.0 - half_h)
}

#[cfg(test)]
#[path = "sheet_tags_tests.rs"]
mod tests;
