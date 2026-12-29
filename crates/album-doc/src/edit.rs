//! Changes to an album, as data. Applying an edit returns how to redo it exactly (edits that
//! hand out ids, such as adding or duplicating spreads, become inserts with those ids, so a
//! redo after an undo gives the same ids) and how to undo it, plus a plain label.

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::catalog::styles;
use crate::cover::{Cover, CoverSpec};
use crate::edit_cover as cover;
use crate::edit_elements as elements;
use crate::edit_layout::Laid;
use crate::edit_spreads as spreads;
use crate::error::{DocError, Result};
use crate::model::{Album, Background, DesignMark, Element, Spread};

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
    /// came from. Id 0 gets a new id; other ids must be the spread's own or unused. An album
    /// design may also change the page, and records what it placed.
    SetLayout {
        spread: u32,
        template: Option<String>,
        elements: Vec<Element>,
        /// None leaves the page as it is.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        background: Option<Background>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        design: Option<Box<DesignMark>>,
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
        Edit::AddSpreads { at, count } => spreads::add(album, *at, *count),
        Edit::InsertSpreads { at, spreads: new } => spreads::insert(album, *at, new.clone()),
        Edit::RemoveSpreads { ids } => spreads::remove(album, ids),
        Edit::DuplicateSpreads { ids } => spreads::duplicate(album, ids),
        Edit::MoveSpreads { ids, to } => spreads::move_spreads(album, ids, *to),
        Edit::Reorder { order } => spreads::reorder_all(album, order),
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
            background,
            design,
        } => crate::edit_layout::set_layout(
            album,
            *spread,
            &Laid {
                template: template.clone(),
                elements: elements.clone(),
                background: background.clone(),
                design: design.as_deref().cloned(),
            },
        ),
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

fn invalid<T>(message: impl Into<String>) -> Result<T> {
    Err(DocError::Invalid(message.into()))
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
