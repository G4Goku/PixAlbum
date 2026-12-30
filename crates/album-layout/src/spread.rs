//! Layouts on a real spread: which frames a layout arranges, the element stack once a ranked
//! layout is applied, and a spread saved as a layout of the user's own.

use album_doc::{
    Adjust, Background, DesignMark, Element, PageMark, PhotoRef, Preset, Rect, Spread,
};

use crate::dress::{Setting, area, dress};
use crate::score::Ranked;
use crate::template::{FreeSlot, LayoutSpec, Scope};

/// The frames a layout arranges: the spread's unlocked photo frames, in stacking order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Group {
    /// Their places in the spread's stack.
    pub at: Vec<usize>,
    /// Their photos; `None` for an empty frame.
    pub photos: Vec<Option<PhotoRef>>,
    /// The user's own adjustments of those photos, which follow them to their new frames.
    pub adjust: Vec<Option<Adjust>>,
}

pub fn group(spread: &Spread) -> Group {
    let mut g = Group::default();
    let mono = spread.design.as_ref().map_or(&[][..], |d| &d.mono);
    for (i, e) in spread.elements.iter().enumerate() {
        if let Element::Photo(f) = e
            && !f.locked
        {
            let mut adjust = f.adjust.clone();
            if let Some(a) = adjust.as_mut().filter(|_| mono.contains(&f.id)) {
                a.mono = false;
            }
            g.at.push(i);
            g.photos.push(f.photo.clone());
            g.adjust
                .push(adjust.filter(|a| f.photo.is_some() && !a.is_neutral()));
        }
    }
    g
}

/// A spread with a layout applied.
#[derive(Debug, Clone, PartialEq)]
pub struct Arranged {
    /// Bottom first; new ones have the ids from `next_id` on, the layout's frames first.
    pub elements: Vec<Element>,
    pub background: Background,
    pub design: Option<DesignMark>,
}

/// The spread with `ranked` applied: its frames where the group's first frame was, everything
/// else in its order. What an earlier album design placed goes, and its page colour, but not
/// words typed over its samples or anything locked. Plain frames take the look of the first old
/// frame the user gave one, else the style's.
pub fn arrange(
    spread: &Spread,
    ranked: &Ranked,
    group: &Group,
    with: &Setting,
    next_id: u32,
) -> Arranged {
    let old = spread.design.clone().unwrap_or_default();
    let page = spread.own_background();
    let mut dressed = dress(ranked, group, page, with);
    if with.look.is_none()
        && let Some(like) = group.at.iter().find_map(|&i| match &spread.elements[i] {
            Element::Photo(f)
                if !old.edged.contains(&f.id)
                    && (f.border.is_some()
                        || f.radius_mm > 0.0
                        || f.corners_mm.is_some()
                        || f.shadow.is_some()) =>
            {
                Some(f)
            }
            _ => None,
        })
    {
        for f in &mut dressed.frames {
            f.border = like.border.clone();
            f.radius_mm = like.radius_mm;
            f.corners_mm = like.corners_mm;
            f.shadow = like.shadow.clone();
        }
    }
    let stays = |i: usize| {
        let gone = old.placed.contains(&spread.elements[i].id())
            && match &spread.elements[i] {
                Element::Photo(_) => false,
                Element::Text(t) => t.sample && !t.locked,
                Element::Shape(s) => !s.locked,
            };
        !gone && !group.at.contains(&i)
    };
    let first = group.at.first().copied().unwrap_or(0);
    let at = (0..first).filter(|&i| stays(i)).count();
    let mut elements: Vec<Element> = (0..spread.elements.len())
        .filter(|&i| stays(i))
        .map(|i| spread.elements[i].clone())
        .collect();
    // No sample words where the user has words of their own.
    dressed.decor.retain(|(_, e)| match e {
        Element::Text(t) => !elements
            .iter()
            .any(|e| matches!(e, Element::Text(own) if covers(area(own), area(t)))),
        _ => true,
    });

    let mut id = next_id;
    let mut take = || {
        id += 1;
        id - 1
    };
    for f in &mut dressed.frames {
        f.id = take();
    }
    for (_, e) in &mut dressed.decor {
        match e {
            Element::Photo(e) => e.id = take(),
            Element::Text(e) => e.id = take(),
            Element::Shape(e) => e.id = take(),
        }
    }
    let id_of = |slots: &[usize]| slots.iter().map(|&k| dressed.frames[k].id).collect();
    let mark = DesignMark {
        placed: dressed.decor.iter().map(|(_, e)| e.id()).collect(),
        mono: id_of(&dressed.mono),
        edged: id_of(&dressed.edged),
        page: dressed.page.clone().map(|set| PageMark {
            before: page.clone(),
            set,
        }),
    };
    let background = dressed.page.unwrap_or_else(|| page.clone());

    // The frames with the decorations between them, each over as many frames as it says.
    let mut stack = Vec::with_capacity(dressed.frames.len() + dressed.decor.len());
    let mut frames = dressed.frames.into_iter();
    for k in 0..=ranked.slots.len() {
        let here = dressed.decor.iter().filter(|(over, _)| *over == k);
        stack.extend(here.map(|(_, e)| e.clone()));
        stack.extend(frames.next().map(Element::Photo));
    }
    elements.splice(at..at, stack);
    Arranged {
        elements,
        background,
        design: (mark != DesignMark::default()).then_some(mark),
    }
}

/// Whether `a` covers a good part of `b`, or the other way round.
fn covers(a: Rect, b: Rect) -> bool {
    let w = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
    let h = (a.y + a.h).min(b.y + b.h) - a.y.max(b.y);
    w > 0.0 && h > 0.0 && w * h > 0.3 * (a.w * a.h).min(b.w * b.h)
}

/// The spread's photo frames as a free-form layout: rects as 0–1 of the spread's trim box
/// (frames wholly outside the bleed are left out, the rest clamped to it), the largest frame the
/// hero. `None` when there is no frame. Rotation is not kept.
pub fn saved_spec(spread: &Spread, preset: &Preset, id: &str) -> Option<LayoutSpec> {
    let size = preset.spread();
    let (bx, by) = (preset.bleed_mm / size.w, preset.bleed_mm / size.h);
    let mut slots: Vec<FreeSlot> = spread
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::Photo(f) => Some(f.rect),
            _ => None,
        })
        .filter_map(|r| {
            let x0 = (r.x / size.w).max(-bx);
            let y0 = (r.y / size.h).max(-by);
            let x1 = ((r.x + r.w) / size.w).min(1.0 + bx);
            let y1 = ((r.y + r.h) / size.h).min(1.0 + by);
            (x1 - x0 > 1e-3 && y1 - y0 > 1e-3).then_some(FreeSlot {
                x: x0,
                y: y0,
                w: x1 - x0,
                h: y1 - y0,
                hero: false,
                look: None,
            })
        })
        .collect();
    let area = |s: &FreeSlot| s.w * size.w * s.h * size.h;
    let hero = (0..slots.len())
        .max_by(|&a, &b| area(&slots[a]).total_cmp(&area(&slots[b])).then(b.cmp(&a)))?;
    slots[hero].hero = true;
    let fold = preset.fold_x().is_some_and(|fold| {
        let f = fold / size.w;
        slots.iter().any(|s| s.x + 1e-6 < f && f < s.x + s.w - 1e-6)
    });
    let scope = if preset.fold_x().is_some() {
        Scope::Spread
    } else {
        Scope::Page
    };
    Some(LayoutSpec {
        id: id.to_owned(),
        scope,
        layout: None,
        pages: None,
        free: Some(slots),
        fold,
        styles: Vec::new(),
        page: None,
        decor: Vec::new(),
        patterns: Vec::new(),
    })
}

#[cfg(test)]
#[path = "spread_tests.rs"]
mod tests;
