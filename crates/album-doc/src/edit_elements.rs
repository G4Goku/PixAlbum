//! Edits to the elements of one spread: add, insert, remove, update and arrange. Like the spread
//! edits, each returns an exact redo (adds become inserts with the ids they were given) and the
//! edits that undo it.

use std::collections::HashSet;

use crate::edit::{Applied, Edit};
use crate::error::{DocError, Result};
use crate::model::{Album, Element};

/// Most elements a spread can hold.
pub const MAX_ELEMENTS: usize = 500;

fn invalid<T>(message: impl Into<String>) -> Result<T> {
    Err(DocError::Invalid(message.into()))
}

/// Checks the spread (or the cover's) is there.
fn spread_at(album: &Album, spread: u32) -> Result<()> {
    match album.spread_by_id(spread) {
        Some(_) => Ok(()),
        None => invalid(format!("No spread with id {spread}.")),
    }
}

/// The elements of a spread `spread_at` found.
fn stack(album: &mut Album, spread: u32) -> &mut Vec<Element> {
    &mut album
        .spread_by_id_mut(spread)
        .expect("checked by spread_at")
        .elements
}

/// "a photo frame" for one element, "3 elements" for more.
fn things(elements: &[&Element]) -> String {
    match elements {
        [one] => format!("a {}", one.noun()),
        many => format!("{} elements", many.len()),
    }
}

/// "the photo frame" for one element, "3 elements" for more.
fn the_things(elements: &[&Element]) -> String {
    match elements {
        [one] => format!("the {}", one.noun()),
        many => format!("{} elements", many.len()),
    }
}

/// Adds the elements on top of the spread's others, with new ids.
pub fn add(album: &mut Album, spread: u32, elements: &[Element]) -> Result<Option<Applied>> {
    spread_at(album, spread)?;
    if elements.is_empty() {
        return Ok(None);
    }
    for e in elements {
        e.check()?;
    }
    if stack(album, spread).len() + elements.len() > MAX_ELEMENTS {
        return invalid(format!("A spread holds at most {MAX_ELEMENTS} elements."));
    }
    let fresh: Vec<Element> = elements
        .iter()
        .map(|e| {
            let mut e = e.clone();
            e.set_id(album.take_id());
            e
        })
        .collect();
    let label = format!("Added {}", things(&elements.iter().collect::<Vec<_>>()));
    let at = stack(album, spread).len() as u32;
    insert(album, spread, at, fresh).map(|a| a.map(|a| Applied { label, ..a }))
}

/// Puts the elements in before position `at` of the spread's stack (0 = bottom).
pub fn insert(
    album: &mut Album,
    spread: u32,
    at: u32,
    elements: Vec<Element>,
) -> Result<Option<Applied>> {
    spread_at(album, spread)?;
    if elements.is_empty() {
        return Ok(None);
    }
    if stack(album, spread).len() + elements.len() > MAX_ELEMENTS {
        return invalid(format!("A spread holds at most {MAX_ELEMENTS} elements."));
    }
    let mut used: HashSet<u32> = album
        .all_spreads()
        .flat_map(|s| std::iter::once(s.id).chain(s.elements.iter().map(Element::id)))
        .collect();
    let mut highest = 0;
    for e in &elements {
        e.check()?;
        let id = e.id();
        if id == 0 || !used.insert(id) {
            return invalid(format!("Id {id} is already in use."));
        }
        highest = highest.max(id);
    }
    album.next_id = album.next_id.max(highest + 1);
    let stack = stack(album, spread);
    let at = (at as usize).min(stack.len());
    let ids: Vec<u32> = elements.iter().map(Element::id).collect();
    let label = format!("Inserted {}", things(&elements.iter().collect::<Vec<_>>()));
    stack.splice(at..at, elements.iter().cloned());
    Ok(Some(Applied {
        label,
        redo: vec![Edit::InsertElements {
            spread,
            at: at as u32,
            elements,
        }],
        undo: vec![Edit::RemoveElements { spread, ids }],
    }))
}

/// Positions of the elements with these ids in the spread's stack, bottom first; every id must
/// be there.
fn positions(stack: &[Element], ids: &[u32]) -> Result<Vec<usize>> {
    if ids.is_empty() {
        return invalid("Choose at least one element.");
    }
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let found: Vec<usize> = (0..stack.len())
        .filter(|&k| wanted.contains(&stack[k].id()))
        .collect();
    if found.len() != wanted.len() {
        let missing = ids.iter().find(|id| !stack.iter().any(|e| e.id() == **id));
        return invalid(format!(
            "No element with id {} on this spread.",
            missing.copied().unwrap_or(0)
        ));
    }
    Ok(found)
}

pub fn remove(album: &mut Album, spread: u32, ids: &[u32]) -> Result<Option<Applied>> {
    spread_at(album, spread)?;
    let stack = stack(album, spread);
    let at = positions(stack, ids)?;
    let label = format!(
        "Deleted {}",
        the_things(&at.iter().map(|&k| &stack[k]).collect::<Vec<_>>())
    );
    // Put back in ascending order, each at its old position.
    let undo = at
        .iter()
        .map(|&k| Edit::InsertElements {
            spread,
            at: k as u32,
            elements: vec![stack[k].clone()],
        })
        .collect();
    let removed: Vec<u32> = at.iter().map(|&k| stack[k].id()).collect();
    stack.retain(|e| !removed.contains(&e.id()));
    Ok(Some(Applied {
        label,
        redo: vec![Edit::RemoveElements {
            spread,
            ids: removed,
        }],
        undo,
    }))
}

/// Replaces elements by id, keeping their place in the stack.
pub fn update(album: &mut Album, spread: u32, elements: &[Element]) -> Result<Option<Applied>> {
    spread_at(album, spread)?;
    let ids: Vec<u32> = elements.iter().map(Element::id).collect();
    if ids.iter().collect::<HashSet<_>>().len() != ids.len() {
        return invalid("Each element can be changed once per edit.");
    }
    let stack = stack(album, spread);
    let at = positions(stack, &ids)?;
    for e in elements {
        e.check()?;
    }
    let changed: Vec<(usize, &Element)> = at
        .iter()
        .filter_map(|&k| {
            let new = elements.iter().find(|e| e.id() == stack[k].id())?;
            (*new != stack[k]).then_some((k, new))
        })
        .collect();
    if changed.is_empty() {
        return Ok(None);
    }
    let label = format!(
        "Changed {}",
        the_things(&changed.iter().map(|(_, e)| *e).collect::<Vec<_>>())
    );
    let mut old = Vec::with_capacity(changed.len());
    let mut new = Vec::with_capacity(changed.len());
    for (k, e) in changed {
        old.push(std::mem::replace(&mut stack[k], e.clone()));
        new.push(e.clone());
    }
    Ok(Some(Applied {
        label,
        redo: vec![Edit::UpdateElements {
            spread,
            elements: new,
        }],
        undo: vec![Edit::UpdateElements {
            spread,
            elements: old,
        }],
    }))
}

/// Puts the spread's elements in this stacking order, bottom first.
pub fn arrange(album: &mut Album, spread: u32, order: &[u32]) -> Result<Option<Applied>> {
    spread_at(album, spread)?;
    let stack = stack(album, spread);
    let old: Vec<u32> = stack.iter().map(Element::id).collect();
    let same_set = order.len() == old.len()
        && order.iter().copied().collect::<HashSet<_>>() == old.iter().copied().collect();
    if !same_set {
        return invalid("A new order must list every element of the spread once.");
    }
    if order == old.as_slice() {
        return Ok(None);
    }
    let mut by_id: Vec<Option<Element>> = std::mem::take(stack).into_iter().map(Some).collect();
    *stack = order
        .iter()
        .map(|id| {
            let k = old.iter().position(|o| o == id).expect("same set of ids");
            by_id[k].take().expect("each id once")
        })
        .collect();
    Ok(Some(Applied {
        label: "Changed the stacking order".into(),
        redo: vec![Edit::ArrangeElements {
            spread,
            order: order.to_vec(),
        }],
        undo: vec![Edit::ArrangeElements { spread, order: old }],
    }))
}

#[cfg(test)]
#[path = "edit_elements_tests.rs"]
mod tests;
