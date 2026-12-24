//! Claude Code's edit ops as album edits. Each op is worked out on a scratch copy of the album
//! as the ops before it left it, so "move s3 5" then "layout s5 next" mean what they say; the
//! caller applies all the edits as one undo step. Photos placed get a smart crop for their
//! frame; spreads that gain or lose photos are laid out again with their best layout.

use album_catalog::Catalog;
use album_doc::{Album, Background, Edit, Element, PhotoFrame, apply as apply_edit};
use album_layout::{LayoutSpec, Title, title_elements, tokens_for};

use crate::design_ops::{DesignOp, LayoutPick};
use crate::error::{LibraryError, Result};
use crate::layouts::{apply as apply_layout, suggest};
use photos::{SMALL, with_photo};

/// The edits for a call's ops.
#[derive(Debug, Clone, PartialEq)]
pub struct Designed {
    pub edits: Vec<Edit>,
    /// The undo step's name: the op's own, or "Made 3 changes".
    pub label: String,
    /// Ids of the spreads the ops changed or added, in album order; deleted ones left out.
    pub spreads: Vec<u32>,
}

/// An op that could not be done: its place in the list (from 0) and why.
#[derive(Debug)]
pub struct OpFailed {
    pub index: usize,
    pub error: LibraryError,
}

/// Works out the edits for `ops` on `album`. Nothing is changed: the caller applies the edits.
/// `confirm` allows deleting spreads.
pub fn design_edits(
    catalog: &Catalog,
    album: &Album,
    saved: &[LayoutSpec],
    ops: &[DesignOp],
    confirm: bool,
) -> std::result::Result<Designed, OpFailed> {
    let mut work = Work {
        catalog,
        saved,
        album: album.clone(),
        edits: Vec::new(),
        touched: Vec::new(),
    };
    let mut labels = Vec::new();
    for (index, op) in ops.iter().enumerate() {
        let label = work
            .op(op, confirm)
            .map_err(|error| OpFailed { index, error })?;
        labels.push(label);
    }
    let label = match labels.as_slice() {
        [one] => one.clone(),
        many => format!("Made {} changes", many.len()),
    };
    let spreads = work
        .album
        .spreads
        .iter()
        .map(|s| s.id)
        .filter(|id| work.touched.contains(id))
        .collect();
    Ok(Designed {
        edits: work.edits,
        label,
        spreads,
    })
}

struct Work<'a> {
    catalog: &'a Catalog,
    saved: &'a [LayoutSpec],
    album: Album,
    edits: Vec<Edit>,
    touched: Vec<u32>,
}

impl Work<'_> {
    /// Does one op on the scratch album and names it.
    fn op(&mut self, op: &DesignOp, confirm: bool) -> Result<String> {
        match op {
            DesignOp::Swap(a, b) => self.swap(*a, *b),
            DesignOp::Replace { old, new } => {
                let (s, e) = self.frame_of(*old)?;
                let photo = self.photo(*new)?;
                let frame = self.frame(s, e)?;
                let changed = with_photo(frame, &photo);
                let spread = self.album.spreads[s].id;
                self.push(Edit::UpdateElements {
                    spread,
                    elements: vec![Element::Photo(changed)],
                })?;
                Ok("Replaced a photo".into())
            }
            DesignOp::Add { spread, photos } => {
                let s = self.spread_at(*spread)?;
                let id = self.album.spreads[s].id;
                let mut elements = Vec::new();
                for &p in photos {
                    let photo = self.photo(p)?;
                    let mut frame = PhotoFrame::new(0, SMALL);
                    frame.photo = Some(photo.reference);
                    elements.push(Element::Photo(frame));
                }
                self.push(Edit::AddElements {
                    spread: id,
                    elements,
                })?;
                self.relayout(id, LayoutPick::Best)?;
                let n = photos.len();
                Ok(format!("Added {} to spread {spread}", photos_text(n)))
            }
            DesignOp::Remove(p) => {
                let (s, e) = self.frame_of(*p)?;
                let frame = self.frame(s, e)?;
                let id = self.album.spreads[s].id;
                self.push(Edit::RemoveElements {
                    spread: id,
                    ids: vec![frame.id],
                })?;
                if has_photo_frames(&self.album, id) {
                    self.relayout(id, LayoutPick::Best)?;
                }
                Ok("Removed a photo".into())
            }
            DesignOp::Layout { spread, pick } => {
                let id = self.album.spreads[self.spread_at(*spread)?].id;
                if !has_photo_frames(&self.album, id) {
                    return Err(invalid(format!(
                        "Spread {spread} has no photos to lay out: add some first (add s{spread} p12 …)."
                    )));
                }
                self.relayout(id, pick.clone())?;
                Ok(format!("Changed the layout of spread {spread}"))
            }
            DesignOp::Text { spread, text } => self.text(*spread, text),
            DesignOp::Background {
                spread,
                texture,
                color,
            } => {
                let id = self.album.spreads[self.spread_at(*spread)?].id;
                let background = match texture {
                    None => Background::Color {
                        color: color.clone(),
                    },
                    Some(texture) => Background::Texture {
                        texture: *texture,
                        color: color.clone(),
                        ink: darker(color, 0.25),
                        scale: 1.0,
                    },
                };
                self.push(Edit::SetBackground {
                    spread: id,
                    background,
                })?;
                Ok(format!("Changed the background of spread {spread}"))
            }
            DesignOp::Move { spread, to } => {
                let id = self.album.spreads[self.spread_at(*spread)?].id;
                let last = self.album.spreads.len() as u32;
                let to = (*to).min(last);
                self.push(Edit::MoveSpreads {
                    ids: vec![id],
                    to: to - 1,
                })?;
                Ok(format!("Moved spread {spread} to {to}"))
            }
            DesignOp::Insert { at } => {
                let before: Vec<u32> = self.album.spreads.iter().map(|s| s.id).collect();
                self.push(Edit::AddSpreads {
                    at: at - 1,
                    count: 1,
                })?;
                if let Some(new) = self.album.spreads.iter().find(|s| !before.contains(&s.id)) {
                    self.touched.push(new.id);
                }
                Ok("Added a spread".into())
            }
            DesignOp::Delete { spreads } => {
                if !confirm {
                    return Err(invalid(
                        "Deleting spreads needs confirm=true (undo brings them back).",
                    ));
                }
                let ids = spreads
                    .iter()
                    .map(|&n| self.spread_at(n).map(|i| self.album.spreads[i].id))
                    .collect::<Result<Vec<_>>>()?;
                self.push(Edit::RemoveSpreads { ids })?;
                Ok(match spreads.len() {
                    1 => "Deleted a spread".into(),
                    n => format!("Deleted {n} spreads"),
                })
            }
            DesignOp::Style(style) => {
                self.push(Edit::SetStyle {
                    style: style.clone(),
                })?;
                Ok(format!("Changed the style to {style}"))
            }
            DesignOp::Undo | DesignOp::Redo | DesignOp::Help => Err(invalid(
                "undo, redo and help go alone in a call, not with other ops.",
            )),
        }
    }

    fn text(&mut self, spread: u32, text: &str) -> Result<String> {
        let s = self.spread_at(spread)?;
        let sp = &self.album.spreads[s];
        let id = sp.id;
        let boxes: Vec<_> = sp
            .elements
            .iter()
            .filter_map(|e| match e {
                Element::Text(t) if !t.locked => Some(t.clone()),
                _ => None,
            })
            .collect();
        if text.trim().is_empty() {
            if !boxes.is_empty() {
                let ids = boxes.iter().map(|t| t.id).collect();
                self.push(Edit::RemoveElements { spread: id, ids })?;
            }
            return Ok(format!("Removed the text of spread {spread}"));
        }
        if let Some(first) = boxes.first() {
            let mut changed = first.clone();
            changed.text = text.to_owned();
            self.push(Edit::UpdateElements {
                spread: id,
                elements: vec![Element::Text(changed)],
            })?;
        } else if has_photo_frames(&self.album, id) {
            return Err(invalid(format!(
                "Spread {spread} has photos and no text box: add a text box in the app first."
            )));
        } else {
            let tokens = tokens_for(&self.album.style, &self.album.preset);
            let title = Title {
                text: text.to_owned(),
                subtitle: None,
            };
            let elements = title_elements(&self.album.preset, &tokens, &title, 0);
            self.push(Edit::AddElements {
                spread: id,
                elements,
            })?;
        }
        Ok(format!("Changed the text of spread {spread}"))
    }

    /// Lays the spread out again with a ranked layout.
    fn relayout(&mut self, spread: u32, pick: LayoutPick) -> Result<()> {
        let ranked = suggest(self.catalog, &self.album, spread, self.saved, None)?;
        if ranked.is_empty() {
            return Err(invalid(
                "No layout fits that many photos on one spread: use fewer.",
            ));
        }
        let current = self.album.spreads[self.album.spread_index(spread).unwrap_or(0)]
            .template
            .clone();
        let at = current.and_then(|c| ranked.iter().position(|r| r.id == c));
        let n = ranked.len();
        let chosen = match pick {
            LayoutPick::Best => ranked[0].id.clone(),
            LayoutPick::Next => ranked[at.map_or(0, |i| (i + 1) % n)].id.clone(),
            LayoutPick::Prev => ranked[at.map_or(n - 1, |i| (i + n - 1) % n)].id.clone(),
            LayoutPick::Id(id) => id,
        };
        let edit = apply_layout(self.catalog, &self.album, spread, &chosen, self.saved, None)?;
        self.push(edit)
    }

    /// Applies `edit` to the scratch album and keeps it.
    fn push(&mut self, edit: Edit) -> Result<()> {
        apply_edit(&mut self.album, &edit)?;
        if let Some(id) = spread_of(&edit) {
            self.touched.push(id);
        }
        self.edits.push(edit);
        Ok(())
    }

    fn spread_at(&self, n: u32) -> Result<usize> {
        let len = self.album.spreads.len();
        (n as usize)
            .checked_sub(1)
            .filter(|&i| i < len)
            .ok_or_else(|| invalid(format!("No spread {n}: the album has {len}.")))
    }
}

fn has_photo_frames(album: &Album, spread: u32) -> bool {
    album.spread_index(spread).is_some_and(|i| {
        album.spreads[i]
            .elements
            .iter()
            .any(|e| matches!(e, Element::Photo(f) if !f.locked))
    })
}

/// The spread an edit changes, for the reply.
fn spread_of(edit: &Edit) -> Option<u32> {
    match edit {
        Edit::SetBackground { spread, .. }
        | Edit::AddElements { spread, .. }
        | Edit::InsertElements { spread, .. }
        | Edit::RemoveElements { spread, .. }
        | Edit::UpdateElements { spread, .. }
        | Edit::ArrangeElements { spread, .. }
        | Edit::SetLayout { spread, .. } => Some(*spread),
        Edit::MoveSpreads { ids, .. } => ids.first().copied(),
        _ => None,
    }
}

/// A darker shade for a texture's marks, as the editor makes it.
fn darker(hex: &str, by: f64) -> String {
    let v = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    let channel = |shift: u32| (f64::from((v >> shift) & 255) * (1.0 - by)).round() as u32;
    format!("#{:02X}{:02X}{:02X}", channel(16), channel(8), channel(0))
}

fn photos_text(n: usize) -> String {
    if n == 1 {
        "a photo".into()
    } else {
        format!("{n} photos")
    }
}

fn name(id: u32) -> String {
    format!("p{id:04}")
}

fn invalid(message: impl Into<String>) -> LibraryError {
    LibraryError::Invalid(message.into())
}

#[path = "design_photos.rs"]
mod photos;

#[cfg(test)]
#[path = "design_tests.rs"]
mod tests;
