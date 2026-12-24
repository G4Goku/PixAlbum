//! The look ops: a photo's crop, and the photo frames' border, corners and shadow.

use album_doc::{Crop, Edit, Element};
use album_layout::placement;

use super::photos::fill;
use super::{Work, invalid, name};
use crate::design_ops::{CropSet, FrameLook, Spreads};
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

    pub(super) fn frames(&mut self, spreads: Spreads, look: &FrameLook) -> Result<String> {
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
                        if let Some(border) = &look.border {
                            f.border.clone_from(border);
                        }
                        if let Some(r) = look.radius_mm {
                            f.radius_mm = r;
                        }
                        if let Some(shadow) = &look.shadow {
                            f.shadow.clone_from(shadow);
                        }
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
}

/// A crop is refused when it lowers the print resolution below half the DPI; moving the centre
/// or zooming out of a photo that is already that low is not.
pub(super) fn too_soft(before: f64, after: f64, dpi: u32) -> bool {
    after < f64::from(dpi) / 2.0 && after < before - 0.5
}
