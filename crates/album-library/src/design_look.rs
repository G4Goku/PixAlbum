//! The look ops: a photo's crop, the photo frames' border, corners and shadow, and the photos'
//! adjustments.

use album_doc::{Crop, Edit, Element};
use album_layout::placement;

use super::photos::fill;
use super::{Work, invalid, name};
use crate::design_ops::{AdjustSet, AdjustTarget, CropSet, FrameLook, Spreads};
use crate::error::Result;

impl Work<'_> {
    pub(super) fn crop(&mut self, photo: u32, set: &CropSet) -> Result<String> {
        let (s, e) = self.frame_of(photo)?;
        let frame = self.frame(s, e)?.clone();
        let placed = self.placed(&frame)?;
        let crop = match set {
            CropSet::Auto => fill(frame.rect, &placed.size),
            CropSet::Set { zoom, centre } => {
                let (cx, cy) = centre.unwrap_or((frame.crop.cx, frame.crop.cy));
                Crop {
                    cx,
                    cy,
                    zoom: *zoom,
                }
            }
        };
        let (w, h) = (f64::from(placed.size.width), f64::from(placed.size.height));
        if w > 0.0 && h > 0.0 {
            let ppi = |crop| {
                let [_, _, pw, ph] = placement(w, h, frame.rect.w, frame.rect.h, crop);
                (w / pw).min(h / ph) * 25.4
            };
            let (before, ppi) = (ppi(frame.crop), ppi(crop));
            let dpi = self.album.preset.dpi;
            if too_soft(before, ppi, dpi) {
                return Err(invalid(format!(
                    "At that zoom {} would print at {ppi:.0} PPI, below half the {dpi} DPI: zoom less.",
                    name(photo)
                )));
            }
        }
        let mut changed = frame;
        changed.crop = crop;
        let spread = self.album.spreads[s].id;
        self.push(Edit::UpdateElements {
            spread,
            elements: vec![Element::Photo(changed)],
        })?;
        Ok(format!("Cropped {}", name(photo)))
    }

    pub(super) fn frames(&mut self, target: AdjustTarget, look: &FrameLook) -> Result<String> {
        let spreads = match target {
            AdjustTarget::Photo(photo) => return self.frame_look(photo, look),
            AdjustTarget::Spreads(spreads) => spreads,
        };
        let targets = match spreads {
            Spreads::One(n) => vec![self.spread_at(n)?],
            Spreads::All => (0..self.album.spreads.len()).collect(),
        };
        let mut any = false;
        for s in targets {
            let sp = &self.album.spreads[s];
            let elements: Vec<Element> = sp
                .elements
                .iter()
                .filter_map(|e| match e {
                    Element::Photo(f) if !f.locked => {
                        let mut f = f.clone();
                        look.apply(&mut f);
                        Some(Element::Photo(f))
                    }
                    _ => None,
                })
                .collect();
            if elements.is_empty() {
                continue;
            }
            any = true;
            let spread = sp.id;
            self.push(Edit::UpdateElements { spread, elements })?;
        }
        match (spreads, any) {
            (Spreads::One(n), false) => Err(invalid(format!(
                "Spread {n} has no photo frames to change."
            ))),
            (Spreads::All, false) => Err(invalid("The album has no photo frames to change.")),
            (Spreads::One(n), true) => Ok(format!("Changed the frames of spread {n}")),
            (Spreads::All, true) => Ok("Changed the frames of every spread".into()),
        }
    }

    fn frame_look(&mut self, photo: u32, look: &FrameLook) -> Result<String> {
        let (s, e) = self.frame_of(photo)?;
        let mut changed = self.frame(s, e)?.clone();
        if changed.locked {
            return Err(invalid(format!("{} is in a locked frame.", name(photo))));
        }
        look.apply(&mut changed);
        let spread = self.album.spreads[s].id;
        self.push(Edit::UpdateElements {
            spread,
            elements: vec![Element::Photo(changed)],
        })?;
        Ok(format!("Changed the frame of {}", name(photo)))
    }
}

impl Work<'_> {
    pub(super) fn adjust(&mut self, target: AdjustTarget, set: &AdjustSet) -> Result<String> {
        if let Some(Some(id)) = &set.look
            && !self.looks.has(id)
        {
            return Err(invalid(format!(
                "No look {id:?}. The looks: {}, or none.",
                self.looks.ids().join(", ")
            )));
        }
        let spreads = match target {
            AdjustTarget::Photo(photo) => return self.adjust_photo(photo, set),
            AdjustTarget::Spreads(spreads) => spreads,
        };
        let targets = match spreads {
            Spreads::One(n) => vec![self.spread_at(n)?],
            Spreads::All => (0..self.album.spreads.len()).collect(),
        };
        let mut any = false;
        for s in targets {
            let sp = &self.album.spreads[s];
            let elements: Vec<Element> = sp
                .elements
                .iter()
                .filter_map(|e| match e {
                    Element::Photo(f) if !f.locked && f.photo.is_some() => {
                        let mut f = f.clone();
                        f.adjust = set.apply(f.adjust.take());
                        Some(Element::Photo(f))
                    }
                    _ => None,
                })
                .collect();
            if elements.is_empty() {
                continue;
            }
            any = true;
            let spread = sp.id;
            self.push(Edit::UpdateElements { spread, elements })?;
        }
        match (spreads, any) {
            (Spreads::One(n), false) => {
                Err(invalid(format!("Spread {n} has no photos to adjust.")))
            }
            (Spreads::All, false) => Err(invalid("The album has no photos to adjust.")),
            (Spreads::One(n), true) => Ok(format!("Adjusted the photos of spread {n}")),
            (Spreads::All, true) => Ok("Adjusted every photo".into()),
        }
    }

    fn adjust_photo(&mut self, photo: u32, set: &AdjustSet) -> Result<String> {
        let (s, e) = self.frame_of(photo)?;
        let mut changed = self.frame(s, e)?.clone();
        if changed.locked {
            return Err(invalid(format!("{} is in a locked frame.", name(photo))));
        }
        changed.adjust = set.apply(changed.adjust.take());
        let spread = self.album.spreads[s].id;
        self.push(Edit::UpdateElements {
            spread,
            elements: vec![Element::Photo(changed)],
        })?;
        Ok(format!("Adjusted {}", name(photo)))
    }
}

/// A crop is refused when it lowers the print resolution below half the DPI; moving the centre
/// or zooming out of a photo that is already that low is not.
pub(super) fn too_soft(before: f64, after: f64, dpi: u32) -> bool {
    after < f64::from(dpi) / 2.0 && after < before - 0.5
}
