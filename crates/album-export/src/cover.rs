//! The cover in an export: one more file, drawn from the album's cover view (`Album::cover_view`)
//! at the export's resolution, named after the album, and kept in the folder's manifest under
//! the cover spread's id like any spread.

use album_doc::{Album, Element, Zone};

use crate::naming::safe;
use crate::preflight::{Issue, Level, Problem, bounds};

/// Lengths closer than this count as touching (mm).
const EPS: f64 = 1e-6;

/// The cover's place in an export's lists of files and photos, where spreads have their index.
pub const COVER: usize = usize::MAX;

/// The place of a PDF export's album PDF, which holds every spread.
pub const WHOLE: usize = usize::MAX - 1;

/// The cover's file name, before it is made unique among the spreads' names.
pub(crate) fn cover_name(album: &Album, extension: &str) -> String {
    format!("{}.{extension}", safe(&format!("{}_cover", album.name)))
}

/// What a report calls the place of a file or photo: the spread's number, 0 for the cover, or
/// None for the album PDF (all of them).
pub fn spread_number(at: usize) -> Option<usize> {
    match at {
        COVER => Some(0),
        WHOLE => None,
        at => Some(at + 1),
    }
}

/// Issues found by checking the cover view (one spread) as the cover's: the spread's own issues
/// only (the view has no album-wide ones worth keeping).
pub fn on_cover(issues: Vec<Issue>) -> Vec<Issue> {
    issues
        .into_iter()
        .filter(|i| i.spread.is_some())
        .map(|i| Issue {
            spread: None,
            cover: true,
            ..i
        })
        .collect()
}

/// What only a cover can get wrong: spine text running onto the joints, and photo frames lying
/// mostly on the wrap.
pub fn cover_checks(album: &Album) -> Vec<Issue> {
    let (Some(cover), Some(b)) = (album.cover.as_ref(), album.cover_box()) else {
        return Vec::new();
    };
    let issue = |element: u32, photo: Option<u32>, problem| Issue {
        level: Level::Warning,
        spread: None,
        cover: true,
        element: Some(element),
        photo,
        problem,
    };
    let mut out = Vec::new();
    for e in &cover.spread.elements {
        match e {
            Element::Text(t) if !t.hidden && !t.text.trim().is_empty() => {
                let r = bounds(t.rect, t.rotation);
                let on_spine = b.zone(r.x + r.w / 2.0) == Zone::Spine;
                let left = b.spine_x();
                if on_spine && (r.x < left - EPS || r.x + r.w > left + b.spine + EPS) {
                    out.push(issue(t.id, None, Problem::SpineText));
                }
            }
            Element::Photo(f) if !f.hidden => {
                let r = bounds(f.rect, f.rotation);
                let inside_w = (r.x + r.w).min(b.w()) - r.x.max(0.0);
                let inside_h = (r.y + r.h).min(b.h) - r.y.max(0.0);
                let inside = inside_w.max(0.0) * inside_h.max(0.0);
                if r.w * r.h > EPS && inside < r.w * r.h / 2.0 {
                    out.push(issue(f.id, f.photo.as_ref().map(|p| p.id), Problem::OnWrap));
                }
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cover_is_named_after_the_album_and_numbered_zero() {
        let mut a =
            album_doc::album_from_json(include_bytes!("../../../fixtures/render/album.json"))
                .unwrap();
        a.name = "Anu: Rahul".into();
        assert_eq!(cover_name(&a, "jpg"), "Anu_ Rahul_cover.jpg");
        assert_eq!(spread_number(COVER), Some(0));
        assert_eq!(spread_number(WHOLE), None);
        assert_eq!(spread_number(2), Some(3));
    }

    #[test]
    fn wide_spine_text_and_frames_on_the_wrap_are_found() {
        let mut a =
            album_doc::album_from_json(include_bytes!("../../../fixtures/render/album.json"))
                .unwrap();
        // The parity cover is clean.
        assert_eq!(cover_checks(&a), Vec::new());
        let b = a.cover_box().unwrap();
        let cover = a.cover.as_mut().unwrap();
        for e in &mut cover.spread.elements {
            match e {
                // Turned, a 6 mm tall box lies 6 mm across a 10.5 mm spine; 14 mm runs over.
                Element::Text(t) if t.rotation == 90.0 => {
                    t.rect.y -= 4.0;
                    t.rect.h = 14.0;
                }
                // The back frame, moved almost off the sheet into the wrap.
                Element::Photo(f) => f.rect.x = -f.rect.w + 2.0,
                _ => {}
            }
        }
        let found: Vec<Problem> = cover_checks(&a).into_iter().map(|i| i.problem).collect();
        assert_eq!(found, vec![Problem::OnWrap, Problem::SpineText]);
        assert!(b.spine < 14.0);
        let marked = on_cover(vec![Issue {
            level: Level::Warning,
            spread: Some(0),
            cover: false,
            element: None,
            photo: Some(1),
            problem: Problem::Missing,
        }]);
        assert!(marked[0].cover && marked[0].spread.is_none());
    }
}
