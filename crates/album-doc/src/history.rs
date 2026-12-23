//! Undo and redo: the last [`HISTORY_LIMIT`] steps, each with the exact edits to redo and to
//! undo it. Saved next to the album, so it survives reopening.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::edit::Edit;

pub const HISTORY_LIMIT: usize = 100;

/// One undoable change, as the user sees it (one key press, one drop, one MCP call).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub label: String,
    pub redo: Vec<Edit>,
    pub undo: Vec<Edit>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct History {
    undo: VecDeque<Step>,
    redo: Vec<Step>,
}

impl History {
    /// Records a new change: the oldest step goes past the limit, and redo is cleared.
    pub(crate) fn record(&mut self, step: Step) {
        self.redo.clear();
        self.undo.push_back(step);
        while self.undo.len() > HISTORY_LIMIT {
            self.undo.pop_front();
        }
    }

    pub(crate) fn take_undo(&mut self) -> Option<Step> {
        self.undo.pop_back()
    }

    pub(crate) fn take_redo(&mut self) -> Option<Step> {
        self.redo.pop()
    }

    pub(crate) fn push_redo(&mut self, step: Step) {
        self.redo.push(step);
    }

    /// After a redo: back on the undo side, keeping the rest of redo.
    pub(crate) fn push_undo(&mut self, step: Step) {
        self.undo.push_back(step);
    }

    pub fn undo_label(&self) -> Option<&str> {
        self.undo.back().map(|s| s.label.as_str())
    }

    pub fn redo_label(&self) -> Option<&str> {
        self.redo.last().map(|s| s.label.as_str())
    }

    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }
}
