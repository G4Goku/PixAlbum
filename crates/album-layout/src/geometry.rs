//! A layout's slots as frame rectangles in millimetres on the spread, whose origin is the top-left
//! corner of its trim box (as element rects are stored).
//!
//! Margins come from the style, but never less than the preset's safe area on trim edges or its
//! gutter on the fold side. Siblings in a split are one style gap apart. A slot that bleeds runs
//! past the trim into the bleed on every trim edge it touches, and with `!` to the fold too.

use album_doc::{Preset, Rect};

use crate::style::Tokens;
use crate::template::{Bleed, FreeSlot, Layout, Node, Parts, Role, Scope};

const EPS: f64 = 1e-6;

/// One placed slot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotRect {
    pub role: Role,
    pub rect: Rect,
    /// It reaches into the bleed on at least one edge.
    pub bleeds: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edge {
    Trim,
    Fold,
}

/// A box to lay out in, with what each of its sides is.
#[derive(Debug, Clone, Copy)]
struct Area {
    rect: Rect,
    left: Edge,
    right: Edge,
}

fn spread_area(preset: &Preset) -> Area {
    let s = preset.spread();
    Area {
        rect: Rect {
            x: 0.0,
            y: 0.0,
            w: s.w,
            h: s.h,
        },
        left: Edge::Trim,
        right: Edge::Trim,
    }
}

/// Left and right page of a two-page spread.
fn page_areas(preset: &Preset) -> Option<[Area; 2]> {
    let fold = preset.fold_x()?;
    let page = |x: f64, left: Edge, right: Edge| Area {
        rect: Rect {
            x,
            y: 0.0,
            w: preset.page.w,
            h: preset.page.h,
        },
        left,
        right,
    };
    Some([
        page(0.0, Edge::Trim, Edge::Fold),
        page(fold, Edge::Fold, Edge::Trim),
    ])
}

/// The layout's slots on this preset and style (tokens already sized for the preset), in tree
/// order, left page first. None when the layout does not apply: a page layout on a two-page
/// spread (pages are paired by spread layouts), or a two-page layout on a one-page spread.
pub fn place(layout: &Layout, preset: &Preset, tokens: &Tokens) -> Option<Vec<SlotRect>> {
    let two_pages = preset.fold_x().is_some();
    let mut out = Vec::with_capacity(layout.photos);
    match (&layout.parts, layout.scope) {
        (Parts::Whole(node), Scope::Spread) => {
            lay_out(node, spread_area(preset), preset, tokens, &mut out)
        }
        (Parts::Whole(node), Scope::Page) => {
            if two_pages {
                return None;
            }
            lay_out(node, spread_area(preset), preset, tokens, &mut out);
        }
        (Parts::Pages(pages), _) => {
            let areas = page_areas(preset)?;
            for (node, area) in pages.iter().zip(areas) {
                if let Some(node) = node {
                    lay_out(node, area, preset, tokens, &mut out);
                }
            }
        }
        (Parts::Free(slots), scope) => {
            if scope == Scope::Page && two_pages {
                return None;
            }
            out.extend(
                slots
                    .iter()
                    .map(|s| free(s, spread_area(preset).rect, preset)),
            );
        }
    }
    Some(out)
}

/// One page layout on the left (0) or right (1) page of a two-page spread.
pub fn place_page(node: &Node, side: usize, preset: &Preset, tokens: &Tokens) -> Vec<SlotRect> {
    let mut out = Vec::new();
    if let Some(areas) = page_areas(preset) {
        lay_out(node, areas[side.min(1)], preset, tokens, &mut out);
    }
    out
}

/// A rectangle in shares of the spread's trim box, in millimetres and cut to the bleed.
pub(crate) fn cut_to_bleed([x, y, w, h]: [f64; 4], preset: &Preset) -> Rect {
    let slot = FreeSlot {
        x,
        y,
        w,
        h,
        hero: false,
        look: None,
    };
    free(&slot, spread_area(preset).rect, preset).rect
}

/// A free-form slot, cut to the bleed: one that reaches past it fills the bleed exactly.
fn free(s: &FreeSlot, area: Rect, preset: &Preset) -> SlotRect {
    let trim = preset.spread();
    let b = preset.bleed_mm;
    let x0 = (area.x + s.x * area.w).max(-b);
    let y0 = (area.y + s.y * area.h).max(-b);
    let x1 = (area.x + (s.x + s.w) * area.w).min(trim.w + b);
    let y1 = (area.y + (s.y + s.h) * area.h).min(trim.h + b);
    let rect = Rect {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    };
    let bleeds = rect.x < -EPS
        || rect.y < -EPS
        || rect.x + rect.w > trim.w + EPS
        || rect.y + rect.h > trim.h + EPS;
    SlotRect {
        role: if s.hero { Role::Hero } else { Role::Normal },
        rect,
        bleeds,
    }
}

fn lay_out(node: &Node, area: Area, preset: &Preset, tokens: &Tokens, out: &mut Vec<SlotRect>) {
    let outer = tokens.margin_mm.max(preset.safe_mm);
    let at_fold = tokens.margin_mm.max(preset.gutter_mm);
    let margin = |e: Edge| if e == Edge::Trim { outer } else { at_fold };
    let r = area.rect;
    let (ml, mr) = (margin(area.left), margin(area.right));
    let content = Rect {
        x: r.x + ml,
        y: r.y + outer,
        w: r.w - ml - mr,
        h: r.h - 2.0 * outer,
    };
    let mut raw = Vec::new();
    split(node, content, tokens.gap_mm, &mut raw);
    for (rect, role, bleed) in raw {
        out.push(extend(rect, role, bleed, content, area, preset.bleed_mm));
    }
}

fn split(node: &Node, rect: Rect, gap: f64, out: &mut Vec<(Rect, Role, Bleed)>) {
    match node {
        Node::Slot { role, bleed } => out.push((rect, *role, *bleed)),
        Node::Space => {}
        Node::Row(parts) | Node::Col(parts) => {
            let across = matches!(node, Node::Row(_));
            let total: f64 = parts.iter().map(|p| p.weight).sum();
            let length = if across { rect.w } else { rect.h };
            let room = (length - gap * (parts.len() - 1) as f64).max(0.0);
            let mut at = if across { rect.x } else { rect.y };
            for p in parts {
                let size = room * p.weight / total;
                let child = if across {
                    Rect {
                        x: at,
                        w: size,
                        ..rect
                    }
                } else {
                    Rect {
                        y: at,
                        h: size,
                        ..rect
                    }
                };
                split(&p.node, child, gap, out);
                at += size + gap;
            }
        }
    }
}

/// Runs a bleeding slot's edges that touch the content box out to the trim (plus bleed), or to
/// the fold.
fn extend(
    rect: Rect,
    role: Role,
    bleed: Bleed,
    content: Rect,
    area: Area,
    bleed_mm: f64,
) -> SlotRect {
    let mut r = rect;
    let mut bleeds = false;
    if bleed != Bleed::None {
        let a = area.rect;
        let reach = |edge: Edge| match (edge, bleed) {
            (Edge::Trim, _) => Some(bleed_mm),
            (Edge::Fold, Bleed::All) => Some(0.0),
            _ => None,
        };
        let (mut x0, mut x1, mut y0, mut y1) = (r.x, r.x + r.w, r.y, r.y + r.h);
        if (x0 - content.x).abs() < EPS
            && let Some(b) = reach(area.left)
        {
            x0 = a.x - b;
            bleeds |= b > 0.0;
        }
        if (x1 - (content.x + content.w)).abs() < EPS
            && let Some(b) = reach(area.right)
        {
            x1 = a.x + a.w + b;
            bleeds |= b > 0.0;
        }
        if (y0 - content.y).abs() < EPS {
            y0 = a.y - bleed_mm;
            bleeds = true;
        }
        if (y1 - (content.y + content.h)).abs() < EPS {
            y1 = a.y + a.h + bleed_mm;
            bleeds = true;
        }
        r = Rect {
            x: x0,
            y: y0,
            w: x1 - x0,
            h: y1 - y0,
        };
    }
    SlotRect {
        role,
        rect: r,
        bleeds,
    }
}

/// Each slot's shape: L landscape, P portrait, S about square.
pub fn signature(slots: &[SlotRect]) -> String {
    slots
        .iter()
        .map(|s| {
            let a = s.rect.w / s.rect.h;
            if a > 1.15 {
                'L'
            } else if a < 0.87 {
                'P'
            } else {
                'S'
            }
        })
        .collect()
}

/// Slots a photo can sensibly fill: at least 20 mm on the short side, no taller than 1:3.5 and
/// no wider than 6:1 (panoramas).
pub fn usable(slots: &[SlotRect]) -> bool {
    slots.iter().all(|s| {
        let (w, h) = (s.rect.w, s.rect.h);
        w.min(h) >= 20.0 && w / h >= 1.0 / 3.5 && w / h <= 6.0
    })
}

#[cfg(test)]
#[path = "geometry_tests.rs"]
mod tests;
