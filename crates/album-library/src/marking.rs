//! Rating, flagging and labelling photos, with undo and redo. The app and MCP share one history
//! per open project, so a change made by Claude can be undone in the app and the other way round.

use std::collections::{HashSet, VecDeque};

use album_catalog::{Catalog, CatalogError, MarkSet, Marks, read_marks, write_marks};

use crate::error::Result;

/// How many changes can be undone.
pub const UNDO_LIMIT: usize = 100;

/// One photo's marks before and after a change.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Change {
    id: i64,
    before: Marks,
    after: Marks,
}

#[derive(Debug, Clone)]
struct Step {
    /// "Rated 3 photos 4 stars"
    label: String,
    changes: Vec<Change>,
}

/// What a mark, undo or redo did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marked {
    /// The photos whose marks changed, with their marks now.
    pub photos: Vec<(i64, Marks)>,
    /// "Rated 3 photos 4 stars", "Undone: Picked 1 photo", "Nothing to undo".
    pub message: String,
}

/// The undo and redo lists of the open project. Start a new one when another project opens.
#[derive(Debug, Default)]
pub struct MarkHistory {
    undo: VecDeque<Step>,
    redo: Vec<Step>,
}

impl MarkHistory {
    /// Changes the marks of the photos in `ids` (unknown ids are skipped). A change that alters
    /// nothing is not added to the history.
    pub fn mark(&mut self, catalog: &mut Catalog, ids: &[i64], set: &MarkSet) -> Result<Marked> {
        set.check()?;
        let mut seen = HashSet::with_capacity(ids.len());
        let ids: Vec<i64> = ids.iter().copied().filter(|id| seen.insert(*id)).collect();
        let tx = catalog.begin_write()?;
        let current = read_marks(&tx, &ids)?;
        let label = set.describe(current.len());
        let changes: Vec<Change> = current
            .into_iter()
            .filter_map(|(id, before)| {
                let after = set.apply(&before);
                (after != before).then_some(Change { id, before, after })
            })
            .collect();
        write_marks(&tx, changes.iter().map(|c| (c.id, &c.after)))?;
        tx.commit().map_err(CatalogError::from)?;

        let photos = changes.iter().map(|c| (c.id, c.after.clone())).collect();
        if !changes.is_empty() {
            self.undo.push_back(Step {
                label: label.clone(),
                changes,
            });
            if self.undo.len() > UNDO_LIMIT {
                self.undo.pop_front();
            }
            self.redo.clear();
        }
        Ok(Marked {
            photos,
            message: label,
        })
    }

    /// Puts back the marks from before the last change.
    pub fn undo(&mut self, catalog: &mut Catalog) -> Result<Marked> {
        let Some(step) = self.undo.pop_back() else {
            return Ok(nothing("Nothing to undo"));
        };
        match restore(catalog, &step, |c| &c.before) {
            Ok(photos) => {
                let message = format!("Undone: {}", step.label);
                self.redo.push(step);
                Ok(Marked { photos, message })
            }
            Err(err) => {
                self.undo.push_back(step);
                Err(err)
            }
        }
    }

    /// Makes the last undone change again.
    pub fn redo(&mut self, catalog: &mut Catalog) -> Result<Marked> {
        let Some(step) = self.redo.pop() else {
            return Ok(nothing("Nothing to redo"));
        };
        match restore(catalog, &step, |c| &c.after) {
            Ok(photos) => {
                let message = format!("Redone: {}", step.label);
                self.undo.push_back(step);
                Ok(Marked { photos, message })
            }
            Err(err) => {
                self.redo.push(step);
                Err(err)
            }
        }
    }

    /// What Undo would undo, for menus: "Rated 3 photos 4 stars".
    pub fn undo_label(&self) -> Option<&str> {
        self.undo.back().map(|s| s.label.as_str())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|s| s.label.as_str())
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}

fn nothing(message: &str) -> Marked {
    Marked {
        photos: Vec::new(),
        message: message.into(),
    }
}

fn restore(
    catalog: &mut Catalog,
    step: &Step,
    pick: impl Fn(&Change) -> &Marks,
) -> Result<Vec<(i64, Marks)>> {
    let tx = catalog.begin_write()?;
    write_marks(&tx, step.changes.iter().map(|c| (c.id, pick(c))))?;
    tx.commit().map_err(CatalogError::from)?;
    Ok(step
        .changes
        .iter()
        .map(|c| (c.id, pick(c).clone()))
        .collect())
}

#[cfg(test)]
#[path = "marking_tests.rs"]
mod tests;
