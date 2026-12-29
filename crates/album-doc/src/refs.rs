//! The photos an edit puts in the album, so the app can fill in fingerprints from its catalog:
//! the UI and Claude Code name photos by id only.

use crate::edit::Edit;
use crate::model::{Background, DesignMark, Element, PhotoRef, Spread};

impl Edit {
    /// Every photo the edit places, in frames and photo backgrounds.
    pub fn photo_refs_mut(&mut self) -> Vec<&mut PhotoRef> {
        let mut out = Vec::new();
        match self {
            Edit::AddElements { elements, .. }
            | Edit::InsertElements { elements, .. }
            | Edit::UpdateElements { elements, .. } => in_elements(elements, &mut out),
            Edit::SetLayout {
                elements,
                background,
                design,
                ..
            } => {
                in_elements(elements, &mut out);
                if let Some(background) = background {
                    in_background(background, &mut out);
                }
                in_design(design.as_deref_mut(), &mut out);
            }
            Edit::SetBackground { background, .. } => in_background(background, &mut out),
            Edit::InsertSpreads { spreads, .. } => {
                for spread in spreads {
                    in_spread(spread, &mut out);
                }
            }
            Edit::ReplaceAll { album } => {
                for spread in &mut album.spreads {
                    in_spread(spread, &mut out);
                }
                if let Some(cover) = &mut album.cover {
                    in_spread(&mut cover.spread, &mut out);
                }
            }
            Edit::AddCover {
                background,
                elements,
                ..
            } => {
                in_background(background, &mut out);
                in_elements(elements, &mut out);
            }
            Edit::SetCover { cover: Some(cover) } => in_spread(&mut cover.spread, &mut out),
            _ => {}
        }
        out
    }
}

fn in_spread<'a>(spread: &'a mut Spread, out: &mut Vec<&'a mut PhotoRef>) {
    in_background(&mut spread.background, out);
    in_design(spread.design.as_mut(), out);
    in_elements(&mut spread.elements, out);
}

/// The page before an album design's colour may be a photo.
fn in_design<'a>(design: Option<&'a mut DesignMark>, out: &mut Vec<&'a mut PhotoRef>) {
    if let Some(page) = design.and_then(|d| d.page.as_mut()) {
        in_background(&mut page.before, out);
    }
}

fn in_background<'a>(background: &'a mut Background, out: &mut Vec<&'a mut PhotoRef>) {
    if let Background::Image { photo, .. } = background {
        out.push(photo);
    }
}

fn in_elements<'a>(elements: &'a mut [Element], out: &mut Vec<&'a mut PhotoRef>) {
    for element in elements {
        if let Element::Photo(frame) = element
            && let Some(photo) = &mut frame.photo
        {
            out.push(photo);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Crop, PhotoFrame, Rect};

    fn framed(id: u32, photo: Option<u32>) -> Element {
        let mut frame = PhotoFrame::new(
            id,
            Rect {
                x: 0.0,
                y: 0.0,
                w: 10.0,
                h: 10.0,
            },
        );
        frame.photo = photo.map(|id| PhotoRef {
            id,
            fp: String::new(),
        });
        Element::Photo(frame)
    }

    #[test]
    fn finds_photos_in_frames_and_backgrounds() {
        let mut add = Edit::AddElements {
            spread: 1,
            elements: vec![framed(1, Some(7)), framed(2, None), framed(3, Some(8))],
        };
        let ids: Vec<u32> = add.photo_refs_mut().iter().map(|p| p.id).collect();
        assert_eq!(ids, [7, 8], "empty frames have none");

        let mut background = Edit::SetBackground {
            spread: 1,
            background: Background::Image {
                photo: PhotoRef {
                    id: 9,
                    fp: String::new(),
                },
                crop: Crop::default(),
                opacity: 1.0,
                color: "#FFFFFF".into(),
            },
        };
        for p in background.photo_refs_mut() {
            p.fp = "abc".into();
        }
        let Edit::SetBackground {
            background: Background::Image { photo, .. },
            ..
        } = background
        else {
            unreachable!()
        };
        assert_eq!(photo.fp, "abc", "refs are filled in place");

        assert!(
            Edit::Rename { name: "A".into() }
                .photo_refs_mut()
                .is_empty()
        );
    }
}
