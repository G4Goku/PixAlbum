//! The ornament op: art from the catalogue placed in the free space on a side of a spread, gold
//! foil unless asked otherwise (film strips are film-black), or a spread's ornaments cleared.

use album_doc::{Edit, Element, Foil, OrnamentKind, Rect, Shape, ShapeKind, ornaments};
use album_layout::{Side, free_space};

use super::text::{shown_rect, side_name};
use super::{Work, invalid};
use crate::design_ops::OrnamentAdd;
use crate::error::Result;

/// Clear space kept round a new ornament.
const GAP_MM: f64 = 4.0;
/// A new piece of art's longest side when no size is given.
const ART_MM: f64 = 40.0;
/// Art this many times wider than tall (dividers) starts wide: a share of the free space, at
/// most a share of the page, as in the editor.
const WIDE: f64 = 2.5;
const WIDE_FREE: f64 = 0.8;
const WIDE_PAGE: f64 = 0.6;
/// Smaller than this, an ornament is not worth adding.
const MIN_MM: f64 = 5.0;
const GOLD: &str = "#C9A24A";
const FILM_BLACK: &str = "#151417";

impl Work<'_> {
    pub(super) fn ornament(&mut self, spread: u32, add: Option<&OrnamentAdd>) -> Result<String> {
        let s = self.spread_at(spread)?;
        let sp = &self.album.spreads[s];
        let id = sp.id;
        let Some(add) = add else {
            let ids: Vec<u32> = sp
                .elements
                .iter()
                .filter_map(|e| match e {
                    Element::Shape(sh) if sh.shape == ShapeKind::Ornament && !sh.locked => {
                        Some(sh.id)
                    }
                    _ => None,
                })
                .collect();
            if ids.is_empty() {
                return Ok(format!("Spread {spread} has no ornaments"));
            }
            let n = ids.len();
            self.push(Edit::RemoveElements { spread: id, ids })?;
            return Ok(format!("Removed {n} ornament(s) from spread {spread}"));
        };
        let o = ornaments()
            .get(&add.id)
            .ok_or_else(|| invalid(format!("No ornament {}.", add.id)))?;
        let name = o.name.to_lowercase();
        let at = side_name(add.at);
        let obstacles: Vec<Rect> = sp.elements.iter().filter_map(shown_rect).collect();
        let free = free_space(&self.album.preset, &obstacles, add.at, GAP_MM)
            .filter(|f| f.w.min(f.h) >= MIN_MM)
            .ok_or_else(|| {
                invalid(format!(
                    "No room for the {name} at={at} on spread {spread}: try another side or another layout."
                ))
            })?;
        let [vw, vh] = o.view;
        let (w, h) = match o.kind {
            // A strip runs the free space's length at its own height (or size=).
            OrnamentKind::Strip => (free.w, add.size_mm.unwrap_or(vh).min(free.h)),
            OrnamentKind::Art => {
                let aspect = vw / vh;
                let wide = (free.w * WIDE_FREE).min(self.album.preset.page.w * WIDE_PAGE);
                let long = add
                    .size_mm
                    .unwrap_or(if aspect >= WIDE { wide } else { ART_MM });
                let (w, h) = if aspect >= 1.0 {
                    (long, long / aspect)
                } else {
                    (long * aspect, long)
                };
                let fit = (free.w / w).min(free.h / h).min(1.0);
                (w * fit, h * fit)
            }
        };
        if w.max(h) < MIN_MM {
            return Err(invalid(format!(
                "No room for the {name} at={at} on spread {spread} (only {:.0} × {:.0} mm free): try another side or another layout.",
                free.w, free.h
            )));
        }
        let y = match add.at {
            Side::Top => free.y,
            Side::Bottom => free.y + free.h - h,
            _ => free.y + (free.h - h) / 2.0,
        };
        let rect = Rect {
            x: free.x + (free.w - w) / 2.0,
            y,
            w,
            h,
        };
        let film = o.kind == OrnamentKind::Strip;
        let fill = add
            .color
            .clone()
            .unwrap_or_else(|| (if film { FILM_BLACK } else { GOLD }).into());
        let mut shape = Shape::ornament(0, rect, &o.id, &fill);
        shape.foil = add
            .foil
            .unwrap_or(if film { None } else { Some(Foil::Gold) });
        self.push(Edit::AddElements {
            spread: id,
            elements: vec![Element::Shape(shape)],
        })?;
        Ok(format!("Added the {name} to spread {spread}"))
    }
}
