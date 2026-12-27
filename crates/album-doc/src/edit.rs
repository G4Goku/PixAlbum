//! Changes to an album, as data. Applying an edit returns how to redo it exactly (edits that
//! hand out ids, such as adding or duplicating spreads, become inserts with those ids, so a
//! redo after an undo gives the same ids) and how to undo it, plus a plain label.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::catalog::styles;
use crate::cover::{Cover, CoverSpec};
use crate::edit_cover as cover;
use crate::edit_elements as elements;
use crate::error::{DocError, Result};
use crate::model::{Album, Background, Element, MAX_SPREADS, Spread};

/// Most spreads one edit adds at once.
const MAX_ADD: u32 = 100;
const MAX_NAME: usize = 120;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Edit {
    Rename {
        name: String,
    },
    /// Adds `count` blank spreads before position `at` (0-based; past the end appends).
    AddSpreads {
        at: u32,
        count: u32,
    },
    /// Puts these spreads in before position `at`. Their ids must not be in use.
    InsertSpreads {
        at: u32,
        spreads: Vec<Spread>,
    },
    RemoveSpreads {
        ids: Vec<u32>,
    },
    /// Copies the spreads (with new ids) right after the last of them.
    DuplicateSpreads {
        ids: Vec<u32>,
    },
    /// Moves the spreads, in album order, so the first of them lands at position `to`.
    MoveSpreads {
        ids: Vec<u32>,
        to: u32,
    },
    /// Puts all spreads in this order (every id once).
    Reorder {
        order: Vec<u32>,
    },
    SetBackground {
        spread: u32,
        background: Background,
    },
    SetStyle {
        style: String,
    },
    /// Replaces the whole album (restoring a version). Its id stays; ids never go backwards.
    ReplaceAll {
        album: Box<Album>,
    },
    /// Adds elements on top of the spread's others; they get new ids.
    AddElements {
        spread: u32,
        elements: Vec<Element>,
    },
    /// Puts elements in before position `at` of the spread's stack (0 = bottom). Their ids must
    /// not be in use.
    InsertElements {
        spread: u32,
        at: u32,
        elements: Vec<Element>,
    },
    RemoveElements {
        spread: u32,
        ids: Vec<u32>,
    },
    /// Replaces elements by id, keeping their place in the stack.
    UpdateElements {
        spread: u32,
        elements: Vec<Element>,
    },
    /// Puts the spread's elements in this stacking order, bottom first (every id once).
    ArrangeElements {
        spread: u32,
        order: Vec<u32>,
    },
    /// Puts these elements (bottom first) in place of the spread's and records the layout they
    /// came from. Id 0 gets a new id; other ids must be the spread's own or unused.
    SetLayout {
        spread: u32,
        template: Option<String>,
        elements: Vec<Element>,
    },
    /// Gives the album a cover (it must have none) with this background and these elements, in
    /// mm from the back board's top-left; they get new ids.
    AddCover {
        spec: CoverSpec,
        background: Background,
        elements: Vec<Element>,
    },
    /// Puts in or takes away the whole cover, ids and all (how adding and removing one redo and
    /// undo).
    SetCover {
        cover: Option<Box<Cover>>,
    },
    RemoveCover,
    /// Changes the lab's sizes: paper, spine, wrap, joint, overhang, boards.
    SetCoverSpec {
        spec: CoverSpec,
    },
}

/// What applying an edit did.
#[derive(Debug, Clone, PartialEq)]
pub struct Applied {
    pub label: String,
    /// Replays the change exactly.
    pub redo: Vec<Edit>,
    /// Takes it back, in order.
    pub undo: Vec<Edit>,
}

/// Applies `edit`. Returns `None` when it would change nothing; on an error the album is left
/// as it was. A cover follows: when the spine changes, its back, spine and front move with it.
pub fn apply(album: &mut Album, edit: &Edit) -> Result<Option<Applied>> {
    let applied = apply_one(album, edit)?;
    if applied.is_some() {
        crate::cover::refit(album);
    }
    Ok(applied)
}

fn apply_one(album: &mut Album, edit: &Edit) -> Result<Option<Applied>> {
    match edit {
        Edit::Rename { name } => rename(album, name),
        Edit::AddSpreads { at, count } => {
            if *count == 0 || *count > MAX_ADD {
                return invalid(format!("Add 1 to {MAX_ADD} spreads at a time."));
            }
            room_for(album, *count as usize)?;
            let spreads = (0..*count)
                .map(|_| Spread::blank(album.take_id()))
                .collect();
            let at = (*at as usize).min(album.spreads.len()) as u32;
            let label = format!("Added {}", spreads_text(*count as usize));
            insert(album, at, spreads).map(|a| a.map(|a| Applied { label, ..a }))
        }
        Edit::InsertSpreads { at, spreads } => insert(album, *at, spreads.clone()),
        Edit::RemoveSpreads { ids } => remove(album, ids),
        Edit::DuplicateSpreads { ids } => duplicate(album, ids),
        Edit::MoveSpreads { ids, to } => move_spreads(album, ids, *to),
        Edit::Reorder { order } => {
            let old: Vec<u32> = album.spreads.iter().map(|s| s.id).collect();
            reorder(album, order, old, "Reordered the spreads".into())
        }
        Edit::SetBackground { spread, background } => set_background(album, *spread, background),
        Edit::SetStyle { style } => set_style(album, style),
        Edit::ReplaceAll { album: new } => replace_all(album, new),
        Edit::AddElements { spread, elements } => elements::add(album, *spread, elements),
        Edit::InsertElements {
            spread,
            at,
            elements,
        } => elements::insert(album, *spread, *at, elements.clone()),
        Edit::RemoveElements { spread, ids } => elements::remove(album, *spread, ids),
        Edit::UpdateElements { spread, elements } => elements::update(album, *spread, elements),
        Edit::ArrangeElements { spread, order } => elements::arrange(album, *spread, order),
        Edit::SetLayout {
            spread,
            template,
            elements,
        } => crate::edit_layout::set_layout(album, *spread, template.clone(), elements),
        Edit::AddCover {
            spec,
            background,
            elements,
        } => cover::add(album, spec, background, elements),
        Edit::SetCover { cover: new } => cover::set(album, new.as_deref()),
        Edit::RemoveCover => cover::remove(album),
        Edit::SetCoverSpec { spec } => cover::set_spec(album, spec),
    }
}

/// Checks there is room for `n` more spreads before any id is handed out.
fn room_for(album: &Album, n: usize) -> Result<()> {
    if album.spreads.len() + n > MAX_SPREADS {
        return invalid(format!("An album has at most {MAX_SPREADS} spreads."));
    }
    Ok(())
}

fn invalid<T>(message: impl Into<String>) -> Result<T> {
    Err(DocError::Invalid(message.into()))
}

fn spreads_text(n: usize) -> String {
    if n == 1 {
        "1 spread".into()
    } else {
        format!("{n} spreads")
    }
}

/// Positions (0-based) of the spreads with these ids, in album order; every id must exist.
fn positions(album: &Album, ids: &[u32]) -> Result<Vec<usize>> {
    if ids.is_empty() {
        return invalid("Choose at least one spread.");
    }
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let found: Vec<usize> = (0..album.spreads.len())
        .filter(|&i| wanted.contains(&album.spreads[i].id))
        .collect();
    if found.len() != wanted.len() {
        let missing = ids.iter().find(|id| album.spread_index(**id).is_none());
        return invalid(format!(
            "No spread with id {}.",
            missing.copied().unwrap_or(0)
        ));
    }
    Ok(found)
}

fn rename(album: &mut Album, name: &str) -> Result<Option<Applied>> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME {
        return invalid(format!("An album name has 1 to {MAX_NAME} characters."));
    }
    if album.name == name {
        return Ok(None);
    }
    let old = std::mem::replace(&mut album.name, name.into());
    Ok(Some(Applied {
        label: "Renamed the album".into(),
        redo: vec![Edit::Rename { name: name.into() }],
        undo: vec![Edit::Rename { name: old }],
    }))
}

fn insert(album: &mut Album, at: u32, spreads: Vec<Spread>) -> Result<Option<Applied>> {
    if spreads.is_empty() {
        return Ok(None);
    }
    room_for(album, spreads.len())?;
    for element in spreads.iter().flat_map(|s| &s.elements) {
        element.check()?;
    }
    if let Some(bad) = spreads
        .iter()
        .find(|s| s.elements.len() > elements::MAX_ELEMENTS)
    {
        return invalid(format!(
            "A spread holds at most {} elements (spread id {}).",
            elements::MAX_ELEMENTS,
            bad.id
        ));
    }
    for spread in &spreads {
        spread.background.check()?;
    }
    let mut used: HashSet<u32> = album
        .all_spreads()
        .flat_map(|s| std::iter::once(s.id).chain(s.elements.iter().map(Element::id)))
        .collect();
    let new_ids = spreads
        .iter()
        .flat_map(|s| std::iter::once(s.id).chain(s.elements.iter().map(Element::id)));
    let mut highest = 0;
    for id in new_ids {
        if id == 0 || !used.insert(id) {
            return invalid(format!("Id {id} is already in use."));
        }
        highest = highest.max(id);
    }
    album.next_id = album.next_id.max(highest + 1);
    let at = (at as usize).min(album.spreads.len());
    let ids: Vec<u32> = spreads.iter().map(|s| s.id).collect();
    let label = format!("Inserted {}", spreads_text(spreads.len()));
    album.spreads.splice(at..at, spreads.iter().cloned());
    Ok(Some(Applied {
        label,
        redo: vec![Edit::InsertSpreads {
            at: at as u32,
            spreads,
        }],
        undo: vec![Edit::RemoveSpreads { ids }],
    }))
}

fn remove(album: &mut Album, ids: &[u32]) -> Result<Option<Applied>> {
    let at = positions(album, ids)?;
    if at.len() == album.spreads.len() {
        return invalid("An album keeps at least one spread.");
    }
    let label = match at.as_slice() {
        [one] => format!("Deleted spread {}", one + 1),
        many => format!("Deleted {}", spreads_text(many.len())),
    };
    // Put back in ascending order, each at its old position.
    let undo = at
        .iter()
        .map(|&i| Edit::InsertSpreads {
            at: i as u32,
            spreads: vec![album.spreads[i].clone()],
        })
        .collect();
    let removed: Vec<u32> = at.iter().map(|&i| album.spreads[i].id).collect();
    album.spreads.retain(|s| !removed.contains(&s.id));
    Ok(Some(Applied {
        label,
        redo: vec![Edit::RemoveSpreads { ids: removed }],
        undo,
    }))
}

fn duplicate(album: &mut Album, ids: &[u32]) -> Result<Option<Applied>> {
    let at = positions(album, ids)?;
    room_for(album, at.len())?;
    let copies: Vec<Spread> = at
        .iter()
        .map(|&i| {
            let mut copy = album.spreads[i].clone();
            copy.id = album.take_id();
            for element in &mut copy.elements {
                element.set_id(album.take_id());
            }
            copy
        })
        .collect();
    let label = match at.as_slice() {
        [one] => format!("Duplicated spread {}", one + 1),
        many => format!("Duplicated {}", spreads_text(many.len())),
    };
    let after_last = *at.last().expect("positions is never empty") as u32 + 1;
    insert(album, after_last, copies).map(|a| a.map(|a| Applied { label, ..a }))
}

fn move_spreads(album: &mut Album, ids: &[u32], to: u32) -> Result<Option<Applied>> {
    let at = positions(album, ids)?;
    let old: Vec<u32> = album.spreads.iter().map(|s| s.id).collect();
    let moving: Vec<u32> = at.iter().map(|&i| old[i]).collect();
    let mut order: Vec<u32> = old
        .iter()
        .copied()
        .filter(|id| !moving.contains(id))
        .collect();
    let to = (to as usize).min(order.len());
    order.splice(to..to, moving.iter().copied());
    let label = match at.as_slice() {
        [one] => format!("Moved spread {} to {}", one + 1, to + 1),
        many => format!("Moved {}", spreads_text(many.len())),
    };
    reorder(album, &order, old, label)
}

fn reorder(
    album: &mut Album,
    order: &[u32],
    old: Vec<u32>,
    label: String,
) -> Result<Option<Applied>> {
    let same_set = order.len() == old.len()
        && order.iter().copied().collect::<HashSet<_>>() == old.iter().copied().collect();
    if !same_set {
        return invalid("A new order must list every spread once.");
    }
    if order == old.as_slice() {
        return Ok(None);
    }
    let mut by_id: Vec<Option<Spread>> = std::mem::take(&mut album.spreads)
        .into_iter()
        .map(Some)
        .collect();
    album.spreads = order
        .iter()
        .map(|id| {
            let i = old.iter().position(|o| o == id).expect("same set of ids");
            by_id[i].take().expect("each id once")
        })
        .collect();
    Ok(Some(Applied {
        label,
        redo: vec![Edit::Reorder {
            order: order.to_vec(),
        }],
        undo: vec![Edit::Reorder { order: old }],
    }))
}

fn set_background(
    album: &mut Album,
    spread: u32,
    background: &Background,
) -> Result<Option<Applied>> {
    background.check()?;
    let label = match album.spread_index(spread) {
        Some(i) => format!("Changed the background of spread {}", i + 1),
        None => "Changed the background of the cover".into(),
    };
    let Some(target) = album.spread_by_id_mut(spread) else {
        return invalid(format!("No spread with id {spread}."));
    };
    if target.background == *background {
        return Ok(None);
    }
    let old = std::mem::replace(&mut target.background, background.clone());
    Ok(Some(Applied {
        label,
        redo: vec![Edit::SetBackground {
            spread,
            background: background.clone(),
        }],
        undo: vec![Edit::SetBackground {
            spread,
            background: old,
        }],
    }))
}

fn set_style(album: &mut Album, style: &str) -> Result<Option<Applied>> {
    let Some(family) = styles().iter().find(|s| s.id == style) else {
        return invalid(format!("There is no style {style:?}."));
    };
    if album.style == style {
        return Ok(None);
    }
    let old = std::mem::replace(&mut album.style, style.into());
    Ok(Some(Applied {
        label: format!("Changed the style to {}", family.name),
        redo: vec![Edit::SetStyle {
            style: style.into(),
        }],
        undo: vec![Edit::SetStyle { style: old }],
    }))
}

fn replace_all(album: &mut Album, new: &Album) -> Result<Option<Applied>> {
    new.check()?;
    let mut new = new.clone();
    new.id = album.id.clone();
    new.next_id = new.next_id.max(album.next_id);
    new.revision = album.revision;
    new.modified_ms = album.modified_ms;
    if new == *album {
        return Ok(None);
    }
    let old = std::mem::replace(album, new.clone());
    Ok(Some(Applied {
        label: "Replaced the album".into(),
        redo: vec![Edit::ReplaceAll {
            album: Box::new(new),
        }],
        undo: vec![Edit::ReplaceAll {
            album: Box::new(old),
        }],
    }))
}

#[cfg(test)]
#[path = "edit_tests.rs"]
mod tests;
