//! Free space on a spread: the largest empty rectangle on a page, inside its safe area and clear
//! of the frames and text already there, for a caption Claude Code adds. It never crosses the
//! fold: each page of a two-page spread is searched by itself.

use album_doc::{Preset, Rect};

/// Where on the spread the space is wanted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Touching the top of the safe area, on either page.
    Top,
    /// Touching the bottom of the safe area, on either page.
    Bottom,
    /// On the left page (on a one-page spread: touching its left edge).
    Left,
    /// On the right page (on a one-page spread: touching its right edge).
    Right,
    /// Anywhere.
    Middle,
}

/// The largest empty rectangle on `side`, at least `gap` mm from every obstacle, or None when no
/// page has room there. Obstacles are spread millimetres (trim box), as elements' rects are.
pub fn free_space(preset: &Preset, obstacles: &[Rect], side: Side, gap: f64) -> Option<Rect> {
    let areas = safe_areas(preset);
    let two = areas.len() == 2;
    let mut best: Option<Rect> = None;
    for (page, area) in areas.iter().enumerate() {
        if two && ((side == Side::Left && page != 0) || (side == Side::Right && page != 1)) {
            continue;
        }
        let blocks: Vec<Rect> = obstacles
            .iter()
            .map(|r| inflate(r, gap))
            .filter(|r| overlaps(r, area))
            .collect();
        if let Some(found) = largest(area, &blocks, side, two)
            && best.is_none_or(|b| found.w * found.h > b.w * b.h)
        {
            best = Some(found);
        }
    }
    best
}

/// Each page's safe area: inside the trim by `safe_mm`, and by `gutter_mm` from the fold.
fn safe_areas(preset: &Preset) -> Vec<Rect> {
    let s = preset.safe_mm;
    let page = preset.page;
    match preset.fold_x() {
        Some(fold) => {
            let g = preset.gutter_mm.max(s);
            vec![
                Rect {
                    x: s,
                    y: s,
                    w: fold - s - g,
                    h: page.h - 2.0 * s,
                },
                Rect {
                    x: fold + g,
                    y: s,
                    w: page.w - s - g,
                    h: page.h - 2.0 * s,
                },
            ]
        }
        None => {
            let spread = preset.spread();
            vec![Rect {
                x: s,
                y: s,
                w: spread.w - 2.0 * s,
                h: spread.h - 2.0 * s,
            }]
        }
    }
    .into_iter()
    .filter(|r| r.w > 0.0 && r.h > 0.0)
    .collect()
}

/// The largest rectangle in `area` that no block overlaps and that meets the side's rule. The
/// best one's edges lie on the area's or the blocks' edges, so only those are tried.
fn largest(area: &Rect, blocks: &[Rect], side: Side, two: bool) -> Option<Rect> {
    let (x0, y0, x1, y1) = (area.x, area.y, area.x + area.w, area.y + area.h);
    let edges = |lo: f64, hi: f64, of: &dyn Fn(&Rect) -> [f64; 2]| {
        let mut v = vec![lo, hi];
        v.extend(blocks.iter().flat_map(of).filter(|&e| e > lo && e < hi));
        v.sort_by(f64::total_cmp);
        v.dedup();
        v
    };
    let xs = edges(x0, x1, &|r| [r.x, r.x + r.w]);
    let ys = edges(y0, y1, &|r| [r.y, r.y + r.h]);
    let mut best: Option<Rect> = None;
    for (i, &left) in xs.iter().enumerate() {
        if side == Side::Left && !two && left != x0 {
            continue;
        }
        for &right in &xs[i + 1..] {
            if side == Side::Right && !two && right != x1 {
                continue;
            }
            for (j, &top) in ys.iter().enumerate() {
                if side == Side::Top && top != y0 {
                    continue;
                }
                for &bottom in &ys[j + 1..] {
                    let r = Rect {
                        x: left,
                        y: top,
                        w: right - left,
                        h: bottom - top,
                    };
                    // Taller ones from here on only overlap more.
                    if blocks.iter().any(|b| overlaps(b, &r)) {
                        break;
                    }
                    if side == Side::Bottom && bottom != y1 {
                        continue;
                    }
                    if best.is_none_or(|b| r.w * r.h > b.w * b.h) {
                        best = Some(r);
                    }
                }
            }
        }
    }
    best
}

fn inflate(r: &Rect, by: f64) -> Rect {
    Rect {
        x: r.x - by,
        y: r.y - by,
        w: r.w + 2.0 * by,
        h: r.h + 2.0 * by,
    }
}

/// True when the two share more than an edge.
fn overlaps(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

#[cfg(test)]
#[path = "free_tests.rs"]
mod tests;
