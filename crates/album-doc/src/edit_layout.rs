//! Laying out a spread: one edit swaps its whole element stack and records the template it came
//! from, so applying a layout is a single undo step that keeps the stack order exactly.

use std::collections::HashSet;

use crate::edit::{Applied, Edit};
use crate::edit_elements::MAX_ELEMENTS;
use crate::error::{DocError, Result};
use crate::model::{Album, Element};

/// Puts `elements` (bottom first) in place of the spread's and sets its template. Elements with
/// id 0 get new ids; other ids must be the spread's own or unused in the album.
pub fn set_layout(
    album: &mut Album,
    spread: u32,
    template: Option<String>,
    elements: &[Element],
) -> Result<Option<Applied>> {
    if album.is_cover(spread) {
        return Err(DocError::Invalid(
            "Layouts are for spreads, not the cover.".into(),
        ));
    }
    let Some(i) = album.spread_index(spread) else {
        return Err(DocError::Invalid(format!("No spread with id {spread}.")));
    };
    if elements.len() > MAX_ELEMENTS {
        return Err(DocError::Invalid(format!(
            "A spread holds at most {MAX_ELEMENTS} elements."
        )));
    }
    if template
        .as_ref()
        .is_some_and(|t| t.is_empty() || t.len() > 64)
    {
        return Err(DocError::Invalid(
            "A layout id has 1 to 64 characters.".into(),
        ));
    }
    let mut used: HashSet<u32> = album
        .spreads
        .iter()
        .enumerate()
        .flat_map(|(j, s)| {
            let own = j == i;
            std::iter::once(s.id).chain(s.elements.iter().filter(move |_| !own).map(Element::id))
        })
        .collect();
    if let Some(cover) = &album.cover {
        used.insert(cover.spread.id);
        used.extend(cover.spread.elements.iter().map(Element::id));
    }
    let mut highest = 0;
    for e in elements {
        e.check()?;
        let id = e.id();
        if id != 0 && !used.insert(id) {
            return Err(DocError::Invalid(format!("Id {id} is already in use.")));
        }
        highest = highest.max(id);
    }
    let current = &album.spreads[i];
    if current.template == template && current.elements == elements {
        return Ok(None);
    }
    album.next_id = album.next_id.max(highest + 1);
    let fresh: Vec<Element> = elements
        .iter()
        .map(|e| {
            let mut e = e.clone();
            if e.id() == 0 {
                e.set_id(album.take_id());
            }
            e
        })
        .collect();
    let s = &mut album.spreads[i];
    let old_elements = std::mem::replace(&mut s.elements, fresh.clone());
    let old_template = std::mem::replace(&mut s.template, template.clone());
    Ok(Some(Applied {
        label: "Changed the layout".into(),
        redo: vec![Edit::SetLayout {
            spread,
            template,
            elements: fresh,
        }],
        undo: vec![Edit::SetLayout {
            spread,
            template: old_template,
            elements: old_elements,
        }],
    }))
}

#[cfg(test)]
#[path = "edit_layout_tests.rs"]
mod tests;
