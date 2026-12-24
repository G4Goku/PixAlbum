//! Layouts the user saved from their own spreads, in one JSON file in the app's config folder and
//! shared by all projects. Ids are `saved-<n>`.

use std::fs;
use std::path::PathBuf;

use album_doc::write_atomic;
use album_layout::LayoutSpec;

use crate::error::{LibraryError, Result};

const PREFIX: &str = "saved-";

/// The most layouts a user keeps.
pub const MAX_SAVED: usize = 500;

pub struct SavedLayouts {
    file: PathBuf,
}

impl SavedLayouts {
    pub fn new(file: PathBuf) -> Self {
        Self { file }
    }

    /// The saved layouts; a missing or unreadable file gives none.
    pub fn list(&self) -> Vec<LayoutSpec> {
        let Ok(bytes) = fs::read(&self.file) else {
            return Vec::new();
        };
        serde_json::from_slice(&bytes).unwrap_or_else(|err| {
            tracing::warn!(%err, file = %self.file.display(), "saved layouts unreadable; ignored");
            Vec::new()
        })
    }

    /// Keeps the layout under a new id, which it returns.
    pub fn save(&self, mut spec: LayoutSpec) -> Result<LayoutSpec> {
        let mut all = self.list();
        if all.len() >= MAX_SAVED {
            return Err(LibraryError::Invalid(format!(
                "You can keep {MAX_SAVED} saved layouts. Remove one first."
            )));
        }
        let next = all
            .iter()
            .filter_map(|s| s.id.strip_prefix(PREFIX)?.parse::<u32>().ok())
            .max()
            .unwrap_or(0)
            + 1;
        spec.id = format!("{PREFIX}{next}");
        all.push(spec.clone());
        self.write(&all)?;
        Ok(spec)
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        let mut all = self.list();
        let before = all.len();
        all.retain(|s| s.id != id);
        if all.len() == before {
            return Err(LibraryError::NotFound("That layout is not saved.".into()));
        }
        self.write(&all)
    }

    fn write(&self, all: &[LayoutSpec]) -> Result<()> {
        let json =
            serde_json::to_vec_pretty(all).map_err(|e| LibraryError::Invalid(e.to_string()))?;
        write_atomic(&self.file, &json)?;
        Ok(())
    }
}
