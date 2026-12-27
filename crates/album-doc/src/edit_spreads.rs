//! Edits to the list of spreads: add, insert, remove, duplicate, move and reorder. Adds become
//! inserts with the ids they were given, so a redo after an undo gives the same ids.

use std::collections::HashSet;

use crate::edit::{Applied, Edit};
use crate::edit_elements::MAX_ELEMENTS;
use crate::error::{DocError, Result};
use crate::model::{Album, Element, MAX_SPREADS, Spread};

/// Most spreads one edit adds at once.
const MAX_ADD: u32 = 100;

fn invalid<T>(message: impl Into<String>) -> Result<T> {
    Err(DocError::Invalid(message.into()))
}

/// Adds `count` blank spreads before position `at`.
pub(crate) fn add(album: &mut Album, at: u32, count: u32) -> Result<Option<Applied>> {
    if count == 0 || count > MAX_ADD {
        return invalid(format!("Add 1 to {MAX_ADD} spreads at a time."));
    }
    room_for(album, count as usize)?;
    let spreads = (0..count).map(|_| Spread::blank(album.take_id())).collect();
    let at = (at as usize).min(album.spreads.len()) as u32;
    let label = format!("Added {}", spreads_text(count as usize));
    insert(album, at, spreads).map(|a| a.map(|a| Applied { label, ..a }))
}

/// Puts all spreads in this order.
pub(crate) fn reorder_all(album: &mut Album, order: &[u32]) -> Result<Option<Applied>> {
    let old: Vec<u32> = album.spreads.iter().map(|s| s.id).collect();
    reorder(album, order, old, "Reordered the spreads".into())
}

/// Checks there is room for `n` more spreads before any id is handed out.
fn room_for(album: &Album, n: usize) -> Result<()> {
    if album.spreads.len() + n > MAX_SPREADS {
        return invalid(format!("An album has at most {MAX_SPREADS} spreads."));
    }
    Ok(())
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

pub(crate) fn insert(album: &mut Album, at: u32, spreads: Vec<Spread>) -> Result<Option<Applied>> {
    if spreads.is_empty() {
        return Ok(None);
    }
    room_for(album, spreads.len())?;
    for element in spreads.iter().flat_map(|s| &s.elements) {
        element.check()?;
    }
    if let Some(bad) = spreads.iter().find(|s| s.elements.len() > MAX_ELEMENTS) {
        return invalid(format!(
            "A spread holds at most {} elements (spread id {}).",
            MAX_ELEMENTS, bad.id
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

pub(crate) fn remove(album: &mut Album, ids: &[u32]) -> Result<Option<Applied>> {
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

pub(crate) fn duplicate(album: &mut Album, ids: &[u32]) -> Result<Option<Applied>> {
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

pub(crate) fn move_spreads(album: &mut Album, ids: &[u32], to: u32) -> Result<Option<Applied>> {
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
