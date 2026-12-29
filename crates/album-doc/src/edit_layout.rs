//! Laying out a spread: one edit swaps its whole element stack and records the template it came
//! from, so applying a layout is a single undo step that keeps the stack order exactly.

use std::collections::HashSet;

use crate::edit::{Applied, Edit};
use crate::edit_elements::MAX_ELEMENTS;
use crate::error::{DocError, Result};
use crate::model::{Album, Background, DesignMark, Element};

/// What a layout leaves on a spread.
pub(crate) struct Laid {
    pub template: Option<String>,
    /// Bottom first.
    pub elements: Vec<Element>,
    /// None leaves the page as it is.
    pub background: Option<Background>,
    pub design: Option<DesignMark>,
}

/// Puts `laid` in place of the spread's elements, template and design record. Elements with id 0
/// get new ids; other ids must be the spread's own or unused in the album.
pub(crate) fn set_layout(album: &mut Album, spread: u32, laid: &Laid) -> Result<Option<Applied>> {
    let Laid {
        template,
        elements,
        background,
        design,
    } = laid;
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
    if let Some(page) = background {
        page.check()?;
    }
    if let Some(page) = design.as_ref().and_then(|d| d.page.as_ref()) {
        page.before.check()?;
        page.set.check()?;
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
    let background = background.as_ref().filter(|b| **b != current.background);
    if current.template == *template
        && current.elements == *elements
        && current.design == *design
        && background.is_none()
    {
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
    let old_design = std::mem::replace(&mut s.design, design.clone());
    let old_background = background.map(|b| std::mem::replace(&mut s.background, b.clone()));
    Ok(Some(Applied {
        label: "Changed the layout".into(),
        redo: vec![Edit::SetLayout {
            spread,
            template: template.clone(),
            elements: fresh,
            background: background.cloned(),
            design: design.clone().map(Box::new),
        }],
        undo: vec![Edit::SetLayout {
            spread,
            template: old_template,
            elements: old_elements,
            background: old_background,
            design: old_design.map(Box::new),
        }],
    }))
}

#[cfg(test)]
#[path = "edit_layout_tests.rs"]
mod tests;
