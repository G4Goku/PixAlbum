//! Presets the user made (custom sizes), kept in one JSON file in the app's config folder and
//! shared by all projects. Albums keep their own copy, so changing these never moves one.

use std::fs;
use std::path::PathBuf;

use crate::atomic::write_atomic;
use crate::error::{DocError, Result};
use crate::preset::{Preset, PresetGroup, builtin_presets};
use crate::store::new_id;

const CUSTOM_PREFIX: &str = "custom-";

pub struct UserPresets {
    file: PathBuf,
}

impl UserPresets {
    pub fn new(file: PathBuf) -> Self {
        Self { file }
    }

    /// The user's presets; a missing or unreadable file gives none.
    pub fn list(&self) -> Vec<Preset> {
        let Ok(bytes) = fs::read(&self.file) else {
            return Vec::new();
        };
        serde_json::from_slice(&bytes).unwrap_or_else(|err| {
            tracing::warn!(%err, file = %self.file.display(), "user presets unreadable; ignored");
            Vec::new()
        })
    }

    /// Adds a preset, or replaces the one with the same id. New ones get a `custom-` id.
    pub fn save(&self, mut preset: Preset) -> Result<Preset> {
        if !preset.id.starts_with(CUSTOM_PREFIX) {
            preset.id = format!("{CUSTOM_PREFIX}{}", new_id());
        }
        preset.group = PresetGroup::Custom;
        preset.name = preset.name.trim().into();
        preset.check()?;
        let mut all = self.list();
        match all.iter_mut().find(|p| p.id == preset.id) {
            Some(old) => *old = preset.clone(),
            None => all.push(preset.clone()),
        }
        self.write(&all)?;
        Ok(preset)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        let mut all = self.list();
        let before = all.len();
        all.retain(|p| p.id != id);
        if all.len() == before {
            return Err(DocError::NotFound("That size is not in your list.".into()));
        }
        self.write(&all)
    }

    /// Built-ins first, then the user's own.
    pub fn all(&self) -> Vec<Preset> {
        builtin_presets()
            .iter()
            .cloned()
            .chain(self.list())
            .collect()
    }

    fn write(&self, all: &[Preset]) -> Result<()> {
        let json = serde_json::to_vec_pretty(all).map_err(|e| DocError::Invalid(e.to_string()))?;
        write_atomic(&self.file, &json)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preset::Size;

    #[test]
    fn save_list_replace_delete() {
        let dir = tempfile::tempdir().unwrap();
        let presets = UserPresets::new(dir.path().join("presets.json"));
        assert!(presets.list().is_empty());
        let mut mine = builtin_presets()[2].clone();
        mine.name = " 11 × 11 for Studio A ".into();
        mine.page = Size { w: 279.4, h: 279.4 };
        let saved = presets.save(mine).unwrap();
        assert!(saved.id.starts_with(CUSTOM_PREFIX));
        assert_eq!(saved.group, PresetGroup::Custom);
        assert_eq!(saved.name, "11 × 11 for Studio A");
        assert_eq!(presets.list(), vec![saved.clone()]);

        let renamed = Preset {
            name: "Studio A square".into(),
            ..saved.clone()
        };
        presets.save(renamed).unwrap();
        assert_eq!(presets.list().len(), 1, "same id replaces");
        assert_eq!(presets.all().len(), builtin_presets().len() + 1);

        presets.delete(&saved.id).unwrap();
        assert!(presets.list().is_empty());
        assert!(presets.delete(&saved.id).is_err());
    }

    #[test]
    fn refuses_impossible_sizes_and_survives_a_bad_file() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("presets.json");
        let presets = UserPresets::new(file.clone());
        let mut bad = builtin_presets()[0].clone();
        bad.page.w = 5.0;
        assert!(presets.save(bad).is_err());
        fs::write(&file, b"not json").unwrap();
        assert!(presets.list().is_empty());
    }
}
