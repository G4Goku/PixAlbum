//! Album versions: full copies in `snapshots/<id>/<ms>-<auto|manual>-r<revision>.json`.
//! Automatic ones are saved on the first open of a day (when the album changed) and before a
//! restore; the newest [`AUTO_KEEP`] are kept. Manual ones stay until deleted.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::atomic::write_atomic;
use crate::edit::Edit;
use crate::error::{DocError, Result};
use crate::migrate::album_from_value;
use crate::model::Album;
use crate::session::AlbumSession;
use crate::store::{AlbumStore, check_id};

pub const AUTO_KEEP: usize = 30;
const DAY_MS: u64 = 86_400_000;

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    /// The file name, which identifies the version.
    pub file: String,
    pub label: String,
    pub created_ms: f64,
    pub auto: bool,
    pub spreads: u32,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VersionFile {
    label: String,
    created_ms: f64,
    auto: bool,
    album: serde_json::Value,
}

/// What a version's file name says: when, which kind, and the album revision it copied.
struct Name {
    file: String,
    ms: u64,
    auto: bool,
    revision: u32,
}

fn parse_name(file: &str) -> Option<Name> {
    let stem = file.strip_suffix(".json")?;
    let mut parts = stem.split('-');
    let ms = parts.next()?.parse().ok()?;
    let auto = match parts.next()? {
        "auto" => true,
        "manual" => false,
        _ => return None,
    };
    let revision = parts.next()?.strip_prefix('r')?.parse().ok()?;
    Some(Name {
        file: file.into(),
        ms,
        auto,
        revision,
    })
}

impl AlbumStore {
    fn versions_dir(&self, id: &str) -> PathBuf {
        self.root().join("snapshots").join(id)
    }

    /// Version names, newest first.
    fn names(&self, id: &str) -> Vec<Name> {
        let Ok(entries) = fs::read_dir(self.versions_dir(id)) else {
            return Vec::new();
        };
        let mut names: Vec<Name> = entries
            .flatten()
            .filter_map(|e| parse_name(&e.file_name().to_string_lossy()))
            .collect();
        names.sort_by(|a, b| b.ms.cmp(&a.ms).then_with(|| b.file.cmp(&a.file)));
        names
    }

    /// Saves a copy of `album` as a version.
    pub fn save_version(
        &self,
        album: &Album,
        label: &str,
        auto: bool,
        now_ms: f64,
    ) -> Result<VersionInfo> {
        check_id(&album.id)?;
        let label = label.trim();
        if label.is_empty() {
            return Err(DocError::Invalid("Give the version a name.".into()));
        }
        let dir = self.versions_dir(&album.id);
        let kind = if auto { "auto" } else { "manual" };
        let ms = now_ms.max(0.0) as u64;
        let file = (1..)
            .map(|n| match n {
                1 => format!("{ms:013}-{kind}-r{}.json", album.revision),
                n => format!("{ms:013}-{kind}-r{}-{n}.json", album.revision),
            })
            .find(|f| !dir.join(f).exists())
            .expect("some name is free");
        let body = VersionFile {
            label: label.into(),
            created_ms: now_ms,
            auto,
            album: serde_json::to_value(album).map_err(|e| DocError::Invalid(e.to_string()))?,
        };
        let json = serde_json::to_vec(&body).map_err(|e| DocError::Invalid(e.to_string()))?;
        write_atomic(&dir.join(&file), &json)?;
        if auto {
            let autos = self.names(&album.id).into_iter().filter(|n| n.auto);
            for old in autos.skip(AUTO_KEEP) {
                let _ = fs::remove_file(dir.join(old.file));
            }
        }
        Ok(VersionInfo {
            file,
            label: label.into(),
            created_ms: now_ms,
            auto,
            spreads: album.spreads.len() as u32,
        })
    }

    /// Saves an automatic version when the album changed since the last one and no automatic
    /// version exists yet today (UTC). Returns whether it saved one.
    pub fn version_on_open(&self, album: &Album, now_ms: f64) -> Result<bool> {
        let names = self.names(&album.id);
        let today = now_ms.max(0.0) as u64 / DAY_MS;
        let unchanged = names.iter().any(|n| n.revision == album.revision);
        let done_today = names.iter().any(|n| n.auto && n.ms / DAY_MS == today);
        if unchanged || done_today {
            return Ok(false);
        }
        self.save_version(album, "Opened", true, now_ms)?;
        Ok(true)
    }

    /// The album's versions, newest first. Unreadable files are skipped.
    pub fn versions(&self, id: &str) -> Result<Vec<VersionInfo>> {
        check_id(id)?;
        Ok(self
            .names(id)
            .into_iter()
            .filter_map(|n| {
                let (album, body) = self.read(id, &n.file).ok()?;
                Some(VersionInfo {
                    file: n.file,
                    label: body.label,
                    created_ms: body.created_ms,
                    auto: body.auto,
                    spreads: album.spreads.len() as u32,
                })
            })
            .collect())
    }

    fn read(&self, id: &str, file: &str) -> Result<(Album, VersionFile)> {
        check_id(id)?;
        if parse_name(file).is_none() {
            return Err(DocError::Invalid(format!("{file:?} is not a version.")));
        }
        let path = self.versions_dir(id).join(file);
        let bytes =
            fs::read(&path).map_err(|_| DocError::NotFound("That version is gone.".into()))?;
        let mut body: VersionFile = serde_json::from_slice(&bytes).map_err(DocError::damaged)?;
        let album = album_from_value(std::mem::take(&mut body.album))?;
        Ok((album, body))
    }

    /// The newest readable version and its label.
    pub(crate) fn latest_version(&self, id: &str) -> Option<(Album, String)> {
        self.names(id)
            .into_iter()
            .find_map(|n| self.read(id, &n.file).ok())
            .map(|(album, body)| (album, body.label))
    }

    /// The album as version `file` of album `id` holds it.
    pub fn version_album(&self, id: &str, file: &str) -> Result<Album> {
        self.read(id, file).map(|(album, _)| album)
    }

    pub fn delete_version(&self, id: &str, file: &str) -> Result<()> {
        self.read(id, file)?;
        fs::remove_file(self.versions_dir(id).join(file))?;
        Ok(())
    }

    /// Makes the open album match a version, as one undoable step (after saving the current
    /// state as an automatic version). Returns the step's label, or `None` when they already
    /// match.
    pub fn restore(
        &self,
        session: &mut AlbumSession,
        file: &str,
        now_ms: f64,
    ) -> Result<Option<String>> {
        let id = session.album().id.clone();
        let (album, body) = self.read(&id, file)?;
        let before = format!("Before restoring “{}”", body.label);
        self.save_version(session.album(), &before, true, now_ms)?;
        let label = format!("Restored “{}”", body.label);
        let restore = Edit::ReplaceAll {
            album: Box::new(album),
        };
        session.edit(&[restore], Some(label), now_ms)
    }
}
