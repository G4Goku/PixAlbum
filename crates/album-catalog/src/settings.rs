//! App settings that the Rust side needs, kept in the app config folder as `settings.json`.
//! Interface preferences (density, thumbnail size) stay in the UI.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::Result;
use crate::project::strip_bom;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Save ratings, rejects and colour labels to `.xmp` sidecar files next to the photos, for
    /// Lightroom, Bridge and other apps. Off by default: then PixAlbum never writes in photo
    /// folders.
    pub xmp_write_back: bool,
}

/// The settings and the file they live in.
pub struct SettingsFile {
    file: PathBuf,
    current: Settings,
}

impl SettingsFile {
    /// Loads the settings. A missing or unreadable file gives the defaults, never an error.
    pub fn load(file: PathBuf) -> Self {
        let current = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(strip_bom(&bytes)).unwrap_or_else(|err| {
                tracing::warn!(%err, "settings file is unreadable; using the defaults");
                Settings::default()
            }),
            Err(_) => Settings::default(),
        };
        Self { file, current }
    }

    pub fn get(&self) -> &Settings {
        &self.current
    }

    /// Saves new settings (write, then rename, so a crash never leaves half a file).
    pub fn set(&mut self, settings: Settings) -> Result<()> {
        if let Some(parent) = self.file.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_vec_pretty(&settings).map_err(std::io::Error::other)?;
        let tmp = self.file.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &self.file)?;
        self.current = settings;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_then_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config").join("settings.json");
        let mut settings = SettingsFile::load(file.clone());
        assert!(
            !settings.get().xmp_write_back,
            "write-back is off by default"
        );
        settings
            .set(Settings {
                xmp_write_back: true,
            })
            .unwrap();
        assert!(SettingsFile::load(file.clone()).get().xmp_write_back);

        // Unknown or missing fields fall back to the defaults.
        fs::write(&file, "\u{feff}{\"later\": 1}").unwrap();
        assert_eq!(SettingsFile::load(file.clone()).get(), &Settings::default());
        fs::write(&file, "not json").unwrap();
        assert_eq!(SettingsFile::load(file).get(), &Settings::default());
    }
}
