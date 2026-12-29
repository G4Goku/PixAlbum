//! The checks every edit runs on an element: values no renderer could draw are refused.

use crate::element::{Element, Rect, ShapeKind, Stroke};
use crate::error::{DocError, Result};
use crate::sfnt::{MAX_FAMILY, usable};

/// Largest coordinate or size, in mm (a 1,500 mm page with room to drag things off it).
const MAX_MM: f64 = 10_000.0;
const MAX_TEXT: usize = 5_000;

impl Element {
    /// Rejects values no renderer could draw: non-finite numbers, sizes out of range, colours
    /// that are not `#RRGGBB`.
    pub fn check(&self) -> Result<()> {
        let (rect, rotation, opacity, shadow) = match self {
            Self::Photo(e) => (e.rect, e.rotation, e.opacity, &e.shadow),
            Self::Text(e) => (e.rect, e.rotation, e.opacity, &e.shadow),
            Self::Shape(e) => (e.rect, e.rotation, e.opacity, &e.shadow),
        };
        check_rect(rect)?;
        within("Rotation", rotation, -3600.0, 3600.0)?;
        within("Opacity", opacity, 0.0, 1.0)?;
        if let Some(s) = shadow {
            within("Shadow offset", s.dx_mm, -50.0, 50.0)?;
            within("Shadow offset", s.dy_mm, -50.0, 50.0)?;
            within("Shadow blur", s.blur_mm, 0.0, 50.0)?;
            within("Shadow opacity", s.opacity, 0.0, 1.0)?;
            check_color(&s.color)?;
        }
        match self {
            Self::Photo(e) => {
                check_radii(e.radius_mm, e.corners_mm)?;
                within("Crop centre", e.crop.cx, 0.0, 1.0)?;
                within("Crop centre", e.crop.cy, 0.0, 1.0)?;
                within("Zoom", e.crop.zoom, 0.1, 20.0)?;
                check_stroke(e.border.as_ref())?;
                if let Some(a) = &e.adjust {
                    a.check()?;
                }
                if let Some(m) = &e.mask {
                    m.check()?;
                }
                if let Some(p) = &e.photo
                    && p.fp.len() > 128
                {
                    return invalid("A photo fingerprint is at most 128 characters.");
                }
            }
            Self::Text(e) => {
                if e.text.chars().count() > MAX_TEXT {
                    return invalid(format!("A text box holds at most {MAX_TEXT} characters."));
                }
                // Any name: an own font may be missing here, and then draws in the default.
                let long = e.font.chars().count() > MAX_FAMILY;
                if e.font.trim().is_empty() || long || !e.font.chars().all(usable) {
                    return invalid("Choose a font from the list.");
                }
                within("Text size", e.size_pt, 1.0, 500.0)?;
                within("Line spacing", e.line_height, 0.5, 4.0)?;
                within("Letter spacing", e.letter_spacing, -20.0, 100.0)?;
                if !(100..=900).contains(&e.weight) {
                    return invalid("Font weight is 100 to 900.");
                }
                check_color(&e.color)?;
            }
            Self::Shape(e) => {
                check_radii(e.radius_mm, e.corners_mm)?;
                if let Some(f) = &e.fade {
                    f.check()?;
                }
                if let Some(fill) = &e.fill {
                    check_color(fill)?;
                }
                check_stroke(e.stroke.as_ref())?;
                if e.shape == ShapeKind::Ornament {
                    let id = e.ornament.as_deref().unwrap_or_default();
                    if crate::ornaments().get(id).is_none() {
                        return invalid(format!(
                            "{id:?} is not an ornament. Ornaments: {}.",
                            crate::ornaments().ids()
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}

fn check_rect(r: Rect) -> Result<()> {
    within("Position", r.x, -MAX_MM, MAX_MM)?;
    within("Position", r.y, -MAX_MM, MAX_MM)?;
    within("Width", r.w, 0.0, MAX_MM)?;
    within("Height", r.h, 0.0, MAX_MM)
}

fn check_radii(radius: f64, corners: Option<[f64; 4]>) -> Result<()> {
    for r in corners.into_iter().flatten().chain([radius]) {
        within("Corner radius", r, 0.0, MAX_MM)?;
    }
    Ok(())
}

fn check_stroke(stroke: Option<&Stroke>) -> Result<()> {
    if let Some(s) = stroke {
        within("Line width", s.width_mm, 0.0, 50.0)?;
        check_color(&s.color)?;
    }
    Ok(())
}

/// `value` must be a finite number from `lo` to `hi`.
pub(crate) fn within(what: &str, value: f64, lo: f64, hi: f64) -> Result<()> {
    if value.is_finite() && (lo..=hi).contains(&value) {
        Ok(())
    } else {
        invalid(format!("{what} must be from {lo} to {hi}."))
    }
}

/// Colours are `#RRGGBB`.
pub(crate) fn check_color(color: &str) -> Result<()> {
    let hex = color.strip_prefix('#').unwrap_or("");
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return invalid(format!("{color:?} is not a colour like #F7F1EB."));
    }
    Ok(())
}

fn invalid<T>(message: impl Into<String>) -> Result<T> {
    Err(DocError::Invalid(message.into()))
}
