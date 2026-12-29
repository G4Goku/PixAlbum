//! Moving photos for the edit ops: swapping and replacing them, choosing a spread's photos and
//! its hero, finding the frame a photo is in, and the photos the catalog has, each cropped to
//! fill its frame.

use album_catalog::{LayoutPhoto, fingerprints, layout_photos};
use album_doc::{Crop, Edit, Element, PhotoFrame, PhotoRef, Rect};
use album_layout::{Area, Keep, smart_crop};

use super::{Work, has_photo_frames, invalid, name, photos_text};
use crate::design_ops::LayoutPick;
use crate::error::{LibraryError, Result};
use crate::layouts::{SuggestedFrame, apply as apply_layout, suggest};

/// A hero layout's largest frame is at least this many times the next.
const HERO: f64 = 1.6;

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

    /// `photos s3 …`: the spread holds exactly these photos, laid out again. Photos placed on
    /// other spreads leave them, and those are laid out again too.
    pub(super) fn photos_on(&mut self, n: u32, ids: &[u32]) -> Result<String> {
        for (i, p) in ids.iter().enumerate() {
            if ids[..i].contains(p) {
                return Err(invalid(format!("{} is listed twice.", name(*p))));
            }
        }
        let s = self.spread_at(n)?;
        let id = self.album.spreads[s].id;
        let leaving: Vec<u32> = self.album.spreads[s]
            .elements
            .iter()
            .filter_map(|e| match e {
                Element::Photo(f)
                    if !f.locked && f.photo.as_ref().is_none_or(|p| !ids.contains(&p.id)) =>
                {
                    Some(f.id)
                }
                _ => None,
            })
            .collect();
        let mut emptied = Vec::new();
        let mut added = Vec::new();
        for &p in ids {
            if !self.on_spread(s, p) {
                added.push(self.take(p, &mut emptied)?);
            }
        }
        if !leaving.is_empty() {
            self.push(Edit::RemoveElements {
                spread: id,
                ids: leaving,
            })?;
        }
        if !added.is_empty() {
            self.push(Edit::AddElements {
                spread: id,
                elements: added,
            })?;
        }
        self.relayout(id, LayoutPick::Best, false)?;
        self.relayout_all(&emptied)?;
        Ok(format!("Put {} on spread {n}", photos_text(ids.len())))
    }

    /// `hero s3 p12`: laid out again with a layout that has one big frame, p12 in it.
    pub(super) fn hero(&mut self, n: u32, p: u32) -> Result<String> {
        let s = self.spread_at(n)?;
        let id = self.album.spreads[s].id;
        let mut emptied = Vec::new();
        if !self.on_spread(s, p) {
            let frame = self.take(p, &mut emptied)?;
            self.push(Edit::AddElements {
                spread: id,
                elements: vec![frame],
            })?;
        }
        let ranked = suggest(self.catalog, &self.album, id, self.saved, None)?;
        let chosen = ranked
            .iter()
            .find(|r| dominant(&r.frames))
            .or(ranked.first())
            .ok_or_else(|| invalid("No layout fits that many photos on one spread: use fewer."))?
            .id
            .clone();
        let edit = apply_layout(
            self.catalog,
            &self.album,
            id,
            &chosen,
            self.saved,
            None,
            None,
        )?;
        self.push(edit)?;
        let mut largest: Option<(usize, f64)> = None;
        let mut at = None;
        for (e, element) in self.album.spreads[s].elements.iter().enumerate() {
            if let Element::Photo(f) = element
                && !f.locked
            {
                let area = f.rect.w * f.rect.h;
                if largest.is_none_or(|(_, a)| area > a) {
                    largest = Some((e, area));
                }
                if at.is_none() && f.photo.as_ref().is_some_and(|r| r.id == p) {
                    at = Some(e);
                }
            }
        }
        if let (Some((big, _)), Some(e)) = (largest, at)
            && big != e
        {
            let fa = self.frame(s, big)?.clone();
            let fb = self.frame(s, e)?.clone();
            let (pa, pb) = (self.placed(&fa)?, self.placed(&fb)?);
            self.push(Edit::UpdateElements {
                spread: id,
                elements: vec![
                    Element::Photo(with_photo(&fa, &pb)),
                    Element::Photo(with_photo(&fb, &pa)),
                ],
            })?;
        }
        self.relayout_all(&emptied)?;
        Ok(format!("Made {} the hero of spread {n}", name(p)))
    }

    fn on_spread(&self, s: usize, p: u32) -> bool {
        self.album.spreads[s]
            .elements
            .iter()
            .any(|e| matches!(e, Element::Photo(f) if f.photo.as_ref().is_some_and(|r| r.id == p)))
    }

    /// A new frame for photo `p`, taking it off the spread where it is placed (noted in
    /// `emptied` to be laid out again).
    fn take(&mut self, p: u32, emptied: &mut Vec<u32>) -> Result<Element> {
        let photo = self.photo(p)?;
        if let Ok((s, e)) = self.frame_of(p) {
            let frame = self.frame(s, e)?.id;
            let spread = self.album.spreads[s].id;
            self.push(Edit::RemoveElements {
                spread,
                ids: vec![frame],
            })?;
            if !emptied.contains(&spread) {
                emptied.push(spread);
            }
        }
        let mut frame = PhotoFrame::new(0, SMALL);
        frame.photo = Some(photo.reference);
        Ok(Element::Photo(frame))
    }

    /// Lays out again the spreads that lost photos and still have some.
    fn relayout_all(&mut self, spreads: &[u32]) -> Result<()> {
        for &spread in spreads {
            if has_photo_frames(&self.album, spread) {
                self.relayout(spread, LayoutPick::Best, false)?;
            }
        }
        Ok(())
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

/// True when one frame is clearly the biggest: a hero layout.
fn dominant(frames: &[SuggestedFrame]) -> bool {
    let mut areas: Vec<f64> = frames.iter().map(|f| f.rect.w * f.rect.h).collect();
    areas.sort_by(|a, b| b.total_cmp(a));
    match areas[..] {
        [] => false,
        [_] => true,
        [a, b, ..] => a >= HERO * b,
    }
}

/// A smart crop that fills the frame (faces join with Step 8).
pub(super) fn fill(rect: Rect, size: &LayoutPhoto) -> Crop {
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
