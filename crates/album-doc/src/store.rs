//! Albums inside a project bundle: `albums/<id>.json`, with its undo history in
//! `albums/<id>.history.json` and its versions under `snapshots/<id>/` (`versions.rs`).
//! Every write is atomic. A damaged album file is set aside, never overwritten, and the album
//! opens from its latest version.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::atomic::{clean_temp_files, write_atomic};
use crate::error::{DocError, Result};
use crate::history::History;
use crate::migrate::{album_from_json, album_to_json};
use crate::model::{Album, NewAlbum, SCHEMA_VERSION};
use crate::preset::Preset;
use crate::session::AlbumSession;

const HISTORY_SUFFIX: &str = ".history.json";
const DAMAGED_MARK: &str = ".damaged-";

/// What the album list shows.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AlbumSummary {
    pub id: String,
    pub name: String,
    pub event: String,
    pub style: String,
    pub preset: Preset,
    pub spreads: u32,
    pub modified_ms: f64,
    /// Set when the file cannot be read; opening it recovers the latest version.
    pub problem: Option<String>,
}

/// An album just opened, with anything the user should know (such as a recovery).
#[derive(Debug)]
pub struct Opened {
    pub session: AlbumSession,
    pub notice: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HistoryFile {
    schema: u32,
    /// The album revision this history ends at; any other means the two no longer match.
    album_revision: u32,
    history: History,
}

#[derive(Debug, Clone)]
pub struct AlbumStore {
    root: PathBuf,
}

impl AlbumStore {
    /// The albums of the project bundle at `bundle_root` (`<name>.pxa`).
    pub fn new(bundle_root: &Path) -> Self {
        Self {
            root: bundle_root.to_path_buf(),
        }
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    fn albums_dir(&self) -> PathBuf {
        self.root.join("albums")
    }

    fn album_path(&self, id: &str) -> PathBuf {
        self.albums_dir().join(format!("{id}.json"))
    }

    fn history_path(&self, id: &str) -> PathBuf {
        self.albums_dir().join(format!("{id}{HISTORY_SUFFIX}"))
    }

    /// Every album, most recently changed first.
    pub fn list(&self) -> Result<Vec<AlbumSummary>> {
        let Ok(entries) = fs::read_dir(self.albums_dir()) else {
            return Ok(Vec::new());
        };
        let mut out = Vec::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let Some(id) = name.strip_suffix(".json") else {
                continue;
            };
            if name.starts_with('.')
                || name.ends_with(HISTORY_SUFFIX)
                || name.contains(DAMAGED_MARK)
            {
                continue;
            }
            out.push(match read_album(&entry.path()) {
                Ok(a) => AlbumSummary {
                    spreads: a.spreads.len() as u32,
                    id: a.id,
                    name: a.name,
                    event: a.event,
                    style: a.style,
                    preset: a.preset,
                    modified_ms: a.modified_ms,
                    problem: None,
                },
                Err(err) => AlbumSummary {
                    id: id.into(),
                    name: id.into(),
                    event: String::new(),
                    style: String::new(),
                    preset: crate::preset::builtin_presets()[0].clone(),
                    spreads: 0,
                    modified_ms: 0.0,
                    problem: Some(err.to_string()),
                },
            });
        }
        out.sort_by(|a, b| b.modified_ms.total_cmp(&a.modified_ms));
        Ok(out)
    }

    fn free_id(&self) -> String {
        loop {
            let id = new_id();
            if !self.album_path(&id).exists() {
                break id;
            }
        }
    }

    /// Makes a new album and writes it.
    pub fn create(&self, spec: NewAlbum, now_ms: f64) -> Result<AlbumSession> {
        let album = Album::new(self.free_id(), spec, now_ms)?;
        self.write(&album, &History::default())?;
        tracing::info!(id = %album.id, spreads = album.spreads.len(), "album created");
        Ok(AlbumSession::new(album, History::default()))
    }

    /// Writes `album` (such as a copy at another size) as a new album with its own id and no
    /// undo history.
    pub fn add(&self, mut album: Album, now_ms: f64) -> Result<AlbumSession> {
        if album.name.trim().is_empty() {
            return Err(DocError::Invalid("Give the album a name.".into()));
        }
        album.name = album.name.trim().to_owned();
        album.id = self.free_id();
        album.revision = 0;
        album.created_ms = now_ms;
        album.modified_ms = now_ms;
        album.check()?;
        self.write(&album, &History::default())?;
        tracing::info!(id = %album.id, spreads = album.spreads.len(), "album added");
        Ok(AlbumSession::new(album, History::default()))
    }

    /// The album as last saved, without opening it (no history, no version).
    pub fn read_saved(&self, id: &str) -> Result<Album> {
        check_id(id)?;
        let path = self.album_path(id);
        if !path.is_file() {
            return Err(DocError::NotFound(format!(
                "Album {id} is not in this project."
            )));
        }
        read_album(&path)
    }

    /// Opens an album with its undo history. On the first open of a day (when it changed since
    /// the last version) a version is saved first.
    pub fn open(&self, id: &str, now_ms: f64) -> Result<Opened> {
        check_id(id)?;
        let cleaned = clean_temp_files(&self.albums_dir());
        if cleaned > 0 {
            tracing::info!(cleaned, "removed temporary files left by a crash");
        }
        let path = self.album_path(id);
        if !path.is_file() {
            return Err(DocError::NotFound(
                "This album is no longer in the project.".into(),
            ));
        }
        match read_album(&path) {
            Ok(album) => {
                let history = self.read_history(&album);
                if let Err(err) = self.version_on_open(&album, now_ms) {
                    tracing::warn!(%err, "could not save the daily version");
                }
                Ok(Opened {
                    session: AlbumSession::new(album, history),
                    notice: None,
                })
            }
            Err(err @ DocError::TooNew { .. }) => Err(err),
            Err(err) => self.recover(id, &path, err, now_ms),
        }
    }

    /// Opens the latest version of an album whose file cannot be read, keeping the bad file.
    fn recover(&self, id: &str, path: &Path, err: DocError, now_ms: f64) -> Result<Opened> {
        let Some((mut album, label)) = self.latest_version(id) else {
            return Err(err);
        };
        let kept = format!("{id}{DAMAGED_MARK}{}.json", now_ms as u64);
        fs::rename(path, self.albums_dir().join(&kept))?;
        tracing::warn!(%err, %kept, "album file damaged; opened its latest version");
        album.id = id.into();
        self.write(&album, &History::default())?;
        Ok(Opened {
            session: AlbumSession::new(album, History::default()),
            notice: Some(format!(
                "The album file could not be read, so PixAlbum opened its latest version (“{label}”). The damaged file is kept as {kept}."
            )),
        })
    }

    fn read_history(&self, album: &Album) -> History {
        let Ok(bytes) = fs::read(self.history_path(&album.id)) else {
            return History::default();
        };
        match serde_json::from_slice::<HistoryFile>(&bytes) {
            Ok(f) if f.schema == SCHEMA_VERSION && f.album_revision == album.revision => f.history,
            Ok(_) => {
                tracing::info!(id = %album.id, "undo history belongs to another album state; dropped");
                History::default()
            }
            Err(err) => {
                tracing::warn!(%err, id = %album.id, "undo history unreadable; dropped");
                History::default()
            }
        }
    }

    /// Writes the album, then its history (stamped with the album's revision).
    pub fn write(&self, album: &Album, history: &History) -> Result<()> {
        write_atomic(&self.album_path(&album.id), &album_to_json(album))?;
        let file = HistoryFile {
            schema: SCHEMA_VERSION,
            album_revision: album.revision,
            history: history.clone(),
        };
        let json = serde_json::to_vec(&file).map_err(|e| DocError::Invalid(e.to_string()))?;
        write_atomic(&self.history_path(&album.id), &json)?;
        Ok(())
    }

    /// Deletes an album; a last version stays in `snapshots/<id>/`, so it can be recovered.
    pub fn delete(&self, id: &str, now_ms: f64) -> Result<()> {
        check_id(id)?;
        let path = self.album_path(id);
        if let Ok(album) = read_album(&path) {
            self.save_version(&album, "Before the album was deleted", false, now_ms)?;
        }
        for file in [path, self.history_path(id)] {
            match fs::remove_file(&file) {
                Err(err) if err.kind() != std::io::ErrorKind::NotFound => return Err(err.into()),
                _ => {}
            }
        }
        tracing::info!(%id, "album deleted");
        Ok(())
    }
}

fn read_album(path: &Path) -> Result<Album> {
    album_from_json(&fs::read(path)?)
}

/// Album ids appear in file names: lowercase letters, digits and dashes only.
pub(crate) fn check_id(id: &str) -> Result<()> {
    let ok = (1..=40).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if ok {
        Ok(())
    } else {
        Err(DocError::Invalid(format!("{id:?} is not an album id.")))
    }
}

pub(crate) fn new_id() -> String {
    let mut bytes = [0u8; 4];
    getrandom::fill(&mut bytes).expect("the operating system's random source is unavailable");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;
