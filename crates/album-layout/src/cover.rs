//! A new cover's first design: the album's background, its name on the front board and, when
//! the spine is wide enough to read, along the spine. Plain text boxes, edited like any other.

use album_doc::{Album, Background, CoverSpec, Edit, Element, Rect};

use crate::style::tokens_for;
use crate::title::text_box;

/// Narrower spines get no title: the letters would be too small to read.
pub const SPINE_TITLE_MM: f64 = 8.0;
/// A letter is about this wide (in ems) on average.
const EM_PER_CHAR: f64 = 0.5;

/// The edit that gives `album` its cover.
pub fn new_cover(album: &Album) -> Edit {
    let spec = CoverSpec::for_binding(album.preset.binding);
    let b = spec.layout(album.preset.page, album.spreads.len());
    let tokens = tokens_for(&album.style, &album.preset);
    let background = match album.spreads.first().map(|s| &s.background) {
        // A photo was cropped for a spread, not for the cover.
        Some(Background::Image { .. }) | None => tokens.background.clone(),
        Some(other) => other.clone(),
    };
    let name = album.name.trim();
    let chars = name.chars().count().max(1) as f64;

    let width = b.board * 0.7;
    let size_mm = (b.h * 0.07).min(width / (EM_PER_CHAR * chars));
    let line = size_mm * 1.2;
    let front = Rect {
        x: b.front_x() + (b.board - width) / 2.0,
        y: b.h * 0.46 - line / 2.0,
        w: width,
        h: line,
    };
    let mut elements = vec![Element::Text(text_box(
        0,
        front,
        name,
        &tokens.title_font,
        size_mm,
        &tokens,
    ))];

    if b.spine >= SPINE_TITLE_MM {
        // Set across, then turned a quarter so it reads from head to tail.
        let length = b.h * 0.6;
        let size_mm = (b.spine * 0.45).min(length / (EM_PER_CHAR * chars));
        let line = size_mm * 1.2;
        let (cx, cy) = (b.spine_x() + b.spine / 2.0, b.h / 2.0);
        let mut t = text_box(
            0,
            Rect {
                x: cx - length / 2.0,
                y: cy - line / 2.0,
                w: length,
                h: line,
            },
            name,
            &tokens.title_font,
            size_mm,
            &tokens,
        );
        t.rotation = 90.0;
        elements.push(Element::Text(t));
    }
    Edit::AddCover {
        spec,
        background,
        elements,
    }
}

#[cfg(test)]
mod tests {
    use album_doc::{NewAlbum, Zone, apply, builtin_presets};

    use super::*;

    fn album(spreads: u32) -> Album {
        let preset = builtin_presets()
            .iter()
            .find(|p| p.id == "square-12")
            .unwrap()
            .clone();
        let spec = NewAlbum {
            name: "Anu & Rahul".into(),
            event: "wedding-kerala".into(),
            style: "royal-heritage".into(),
            preset,
            spreads,
        };
        Album::new("a".into(), spec, 0.0).unwrap()
    }

    fn texts(a: &Album) -> Vec<(Rect, f64)> {
        let c = a.cover.as_ref().unwrap();
        c.spread
            .elements
            .iter()
            .map(|e| match e {
                Element::Text(t) => (t.rect, t.rotation),
                _ => panic!("only text"),
            })
            .collect()
    }

    #[test]
    fn the_front_gets_the_name_and_a_wide_spine_gets_it_turned() {
        let mut a = album(20); // 20 × 1.2 + 5 = 29 mm spine
        let edit = new_cover(&a);
        apply(&mut a, &edit).unwrap();
        a.check().unwrap();
        let b = a.cover_box().unwrap();
        let t = texts(&a);
        assert_eq!(t.len(), 2);
        let (front, _) = t[0];
        assert_eq!(b.zone(front.x + front.w / 2.0), Zone::Front);
        assert!(front.x >= b.front_x() && front.x + front.w <= b.front_x() + b.board);
        let (spine, turn) = t[1];
        assert_eq!(turn, 90.0);
        assert_eq!(b.zone(spine.x + spine.w / 2.0), Zone::Spine);
        // Turned, its height lies across the spine.
        assert!(spine.h <= b.spine);
    }

    #[test]
    fn a_thin_spine_gets_no_title() {
        let mut a = album(1);
        a.preset.binding = album_doc::Binding::PressBook; // 0.25 + 5 → 5 mm
        let edit = new_cover(&a);
        apply(&mut a, &edit).unwrap();
        assert_eq!(texts(&a).len(), 1);
    }
}
