//! Moving photos for the edit ops: swapping and replacing them, finding the frame a photo is
//! in, and the photos the catalog has, each cropped to fill its frame.

use album_catalog::{LayoutPhoto, fingerprints, layout_photos};
use album_doc::{Crop, Edit, Element, PhotoFrame, PhotoRef, Rect};
use album_layout::{Area, Keep, smart_crop};

use super::{Work, invalid, name};
use crate::error::{LibraryError, Result};

impl Work<'_> {
    pub(super) fn swap(&mut self, a: u32, b: u32) -> Result<String> {
        if a == b {
            return Err(invalid("Swap two different photos."));
        }
        let (sa, ea) = self.frame_of(a)?;
        let (sb, eb) = self.frame_of(b)?;
        let fa = self.frame(sa, ea)?;
        let fb = self.frame(sb, eb)?;
        let pa = self.placed(fa)?;
        let pb = self.placed(fb)?;
        let (na, nb) = (with_photo(fa, &pb), with_photo(fb, &pa));
        let (ia, ib) = (self.album.spreads[sa].id, self.album.spreads[sb].id);
        if ia == ib {
            self.push(Edit::UpdateElements {
                spread: ia,
                elements: vec![Element::Photo(na), Element::Photo(nb)],
            })?;
        } else {
            self.push(Edit::UpdateElements {
                spread: ia,
                elements: vec![Element::Photo(na)],
            })?;
            self.push(Edit::UpdateElements {
                spread: ib,
                elements: vec![Element::Photo(nb)],
            })?;
        }
        Ok("Swapped two photos".into())
    }

    /// The first frame holding photo `id`, in album order: (spread index, element index).
    pub(super) fn frame_of(&self, id: u32) -> Result<(usize, usize)> {
        for (s, spread) in self.album.spreads.iter().enumerate() {
            for (e, element) in spread.elements.iter().enumerate() {
                if let Element::Photo(f) = element
                    && f.photo.as_ref().is_some_and(|p| p.id == id)
                {
                    return Ok((s, e));
                }
            }
        }
        Err(LibraryError::NotFound(format!(
            "{} is not in the album.",
            name(id)
        )))
    }

    pub(super) fn frame(&self, s: usize, e: usize) -> Result<&PhotoFrame> {
        match &self.album.spreads[s].elements[e] {
            Element::Photo(f) if f.locked => Err(invalid(format!(
                "The frame of {} is locked: unlock it in the app first.",
                f.photo.as_ref().map_or_else(String::new, |p| name(p.id))
            ))),
            Element::Photo(f) => Ok(f),
            _ => Err(invalid("That is not a photo frame.")),
        }
    }

    /// The photo in a frame, with its size from the catalog.
    pub(super) fn placed(&self, frame: &PhotoFrame) -> Result<Photo> {
        let reference = frame
            .photo
            .clone()
            .ok_or_else(|| invalid("That frame is empty."))?;
        let size = layout_photos(self.catalog.conn(), &[reference.id])?
            .remove(&reference.id)
            .unwrap_or_default();
        Ok(Photo { reference, size })
    }

    /// A photo of the project, by id.
    pub(super) fn photo(&self, id: u32) -> Result<Photo> {
        let conn = self.catalog.conn();
        let fp = fingerprints(conn, &[id])?.remove(&id).ok_or_else(|| {
            LibraryError::NotFound(format!("{} is not in this project.", name(id)))
        })?;
        let size = layout_photos(conn, &[id])?.remove(&id).unwrap_or_default();
        Ok(Photo {
            reference: PhotoRef { id, fp },
            size,
        })
    }
}

/// Where a new frame sits until its spread is laid out again.
pub(super) const SMALL: Rect = Rect {
    x: 0.0,
    y: 0.0,
    w: 10.0,
    h: 10.0,
};

pub(super) struct Photo {
    pub(super) reference: PhotoRef,
    pub(super) size: LayoutPhoto,
}

/// The frame holding `photo`, cropped to fill it.
pub(super) fn with_photo(frame: &PhotoFrame, photo: &Photo) -> PhotoFrame {
    let mut changed = frame.clone();
    changed.photo = Some(photo.reference.clone());
    changed.crop = fill(frame.rect, &photo.size);
    changed
}

/// A smart crop that fills the frame (faces join with Step 8).
fn fill(rect: Rect, size: &LayoutPhoto) -> Crop {
    if size.width == 0 || size.height == 0 || rect.w <= 0.0 || rect.h <= 0.0 {
        return Crop::default();
    }
    let keep = Keep {
        safe: Area {
            x0: 0.0,
            y0: 0.0,
            x1: rect.w,
            y1: rect.h,
        },
        band: None,
    };
    smart_crop(
        f64::from(size.width),
        f64::from(size.height),
        rect.w,
        rect.h,
        &[],
        &keep,
    )
    .crop
}
