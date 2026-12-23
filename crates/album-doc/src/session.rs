//! An open album with its undo history. Every change, undo and redo bumps the album's
//! revision and marks it unsaved; a failed change leaves the album exactly as it was.

use crate::edit::{Edit, apply};
use crate::error::Result;
use crate::history::{History, Step};
use crate::model::Album;

#[derive(Debug, Clone)]
pub struct AlbumSession {
    album: Album,
    history: History,
    dirty: bool,
}

impl AlbumSession {
    pub fn new(album: Album, history: History) -> Self {
        Self {
            album,
            history,
            dirty: false,
        }
    }

    pub fn album(&self) -> &Album {
        &self.album
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn undo_label(&self) -> Option<&str> {
        self.history.undo_label()
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.history.redo_label()
    }

    /// Whether there are changes the store has not written yet.
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// What to write: copies, so the store can save without holding the session.
    pub fn to_save(&self) -> (Album, History) {
        (self.album.clone(), self.history.clone())
    }

    /// Records that the album at `revision` is on disk. A change made while it was being
    /// written keeps the album unsaved.
    pub fn mark_saved(&mut self, revision: u32) {
        if self.album.revision == revision {
            self.dirty = false;
        }
    }

    /// Applies `edits` as one undo step, labelled `label` or after what the edits did.
    /// Returns the step's label, or `None` when nothing changed (no step is recorded).
    pub fn edit(
        &mut self,
        edits: &[Edit],
        label: Option<String>,
        now_ms: f64,
    ) -> Result<Option<String>> {
        let before = self.album.clone();
        let mut labels = Vec::new();
        let mut redo = Vec::new();
        let mut undo_parts = Vec::new();
        for edit in edits {
            match apply(&mut self.album, edit) {
                Ok(Some(applied)) => {
                    labels.push(applied.label);
                    redo.extend(applied.redo);
                    undo_parts.push(applied.undo);
                }
                Ok(None) => {}
                Err(err) => {
                    self.album = before;
                    return Err(err);
                }
            }
        }
        if labels.is_empty() {
            return Ok(None);
        }
        let label = label.unwrap_or_else(|| match labels.len() {
            1 => labels.remove(0),
            n => format!("{} and {} more", labels[0], n - 1),
        });
        let undo = undo_parts.into_iter().rev().flatten().collect();
        self.history.record(Step {
            label: label.clone(),
            redo,
            undo,
        });
        self.changed(now_ms);
        Ok(Some(label))
    }

    /// Takes back the last step; returns its label, or `None` when there is nothing to undo.
    pub fn undo(&mut self, now_ms: f64) -> Result<Option<String>> {
        let Some(step) = self.history.take_undo() else {
            return Ok(None);
        };
        self.replay(&step.undo, &step)?;
        let label = step.label.clone();
        self.history.push_redo(step);
        self.changed(now_ms);
        Ok(Some(label))
    }

    /// Does the last undone step again; returns its label, or `None` when there is none.
    pub fn redo(&mut self, now_ms: f64) -> Result<Option<String>> {
        let Some(step) = self.history.take_redo() else {
            return Ok(None);
        };
        self.replay(&step.redo, &step)?;
        let label = step.label.clone();
        self.history.push_undo(step);
        self.changed(now_ms);
        Ok(Some(label))
    }

    /// Applies recorded edits. They were exact when recorded, so a failure means the album and
    /// its history no longer match: the album is restored and the history dropped.
    fn replay(&mut self, edits: &[Edit], step: &Step) -> Result<()> {
        let before = self.album.clone();
        for edit in edits {
            if let Err(err) = apply(&mut self.album, edit) {
                tracing::warn!(%err, step = %step.label, "undo history no longer fits the album; dropped");
                self.album = before;
                self.history.clear();
                return Err(err);
            }
        }
        Ok(())
    }

    fn changed(&mut self, now_ms: f64) {
        self.album.revision = self.album.revision.wrapping_add(1);
        self.album.modified_ms = now_ms;
        self.dirty = true;
    }
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
