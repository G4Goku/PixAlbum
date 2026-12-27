//! Edits to the cover: add one, put one back or take it away, and change the lab's sizes. The
//! cover's elements change through the element edits, by the cover spread's id.

use std::collections::HashSet;

use crate::cover::{Cover, CoverSpec};
use crate::edit::{Applied, Edit};
use crate::edit_elements::MAX_ELEMENTS;
use crate::error::{DocError, Result};
use crate::model::{Album, Background, Element, Spread};

fn invalid<T>(message: impl Into<String>) -> Result<T> {
    Err(DocError::Invalid(message.into()))
}

/// A new cover with this background and these elements, which get new ids.
pub fn add(
    album: &mut Album,
    spec: &CoverSpec,
    background: &Background,
    elements: &[Element],
) -> Result<Option<Applied>> {
    if album.cover.is_some() {
        return invalid("The album already has a cover.");
    }
    spec.check()?;
    background.check()?;
    if elements.len() > MAX_ELEMENTS {
        return invalid(format!("A cover holds at most {MAX_ELEMENTS} elements."));
    }
    for e in elements {
        e.check()?;
    }
    let mut spread = Spread::blank(album.take_id());
    spread.background = background.clone();
    spread.elements = elements
        .iter()
        .map(|e| {
            let mut e = e.clone();
            e.set_id(album.take_id());
            e
        })
        .collect();
    let cover = Cover {
        spread,
        spec: spec.clone(),
        laid: spec.layout(album.preset.page, album.spreads.len()),
    };
    album.cover = Some(cover.clone());
    Ok(Some(Applied {
        label: "Added a cover".into(),
        redo: vec![Edit::SetCover {
            cover: Some(Box::new(cover)),
        }],
        undo: vec![Edit::SetCover { cover: None }],
    }))
}

/// Puts this cover in place of the album's (or takes it away), ids as they are.
pub fn set(album: &mut Album, cover: Option<&Cover>) -> Result<Option<Applied>> {
    if album.cover.as_ref() == cover {
        return Ok(None);
    }
    if let Some(c) = cover {
        check(album, c)?;
    }
    let old = std::mem::replace(&mut album.cover, cover.cloned());
    let label = match (&old, cover) {
        (None, Some(_)) => "Added a cover",
        (Some(_), None) => "Removed the cover",
        _ => "Changed the cover",
    };
    Ok(Some(Applied {
        label: label.into(),
        redo: vec![Edit::SetCover {
            cover: cover.cloned().map(Box::new),
        }],
        undo: vec![Edit::SetCover {
            cover: old.map(Box::new),
        }],
    }))
}

/// A cover to put in: valid, with ids no spread uses.
fn check(album: &mut Album, c: &Cover) -> Result<()> {
    c.spec.check()?;
    c.spread.background.check()?;
    if c.spread.elements.len() > MAX_ELEMENTS {
        return invalid(format!("A cover holds at most {MAX_ELEMENTS} elements."));
    }
    let mut used: HashSet<u32> = album
        .spreads
        .iter()
        .flat_map(|s| std::iter::once(s.id).chain(s.elements.iter().map(Element::id)))
        .collect();
    let mut highest = 0;
    let ids = std::iter::once(c.spread.id).chain(c.spread.elements.iter().map(Element::id));
    for id in ids {
        if id == 0 || !used.insert(id) {
            return invalid(format!("Id {id} is already in use."));
        }
        highest = highest.max(id);
    }
    for e in &c.spread.elements {
        e.check()?;
    }
    album.next_id = album.next_id.max(highest + 1);
    Ok(())
}

pub fn remove(album: &mut Album) -> Result<Option<Applied>> {
    if album.cover.is_none() {
        return invalid("The album has no cover.");
    }
    set(album, None)
}

/// New lab sizes; the cover's elements follow its parts (see `cover::refit`).
pub fn set_spec(album: &mut Album, spec: &CoverSpec) -> Result<Option<Applied>> {
    let Some(cover) = album.cover.as_mut() else {
        return invalid("The album has no cover.");
    };
    spec.check()?;
    if cover.spec == *spec {
        return Ok(None);
    }
    let label = if cover.spec.paper != spec.paper {
        "Changed the cover's paper".to_string()
    } else if cover.spec.spine_mm != spec.spine_mm {
        match spec.spine_mm {
            Some(mm) => format!("Set the spine to {mm} mm"),
            None => "Worked out the spine from the paper".into(),
        }
    } else {
        "Changed the cover's sizes".into()
    };
    let old = std::mem::replace(&mut cover.spec, spec.clone());
    Ok(Some(Applied {
        label,
        redo: vec![Edit::SetCoverSpec { spec: spec.clone() }],
        undo: vec![Edit::SetCoverSpec { spec: old }],
    }))
}
