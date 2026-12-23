//! The project bundle: a `<name>.pxa` folder holding `project.json` and `catalog.sqlite`.
//! Originals stay where they are; the bundle only references them.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::db::Catalog;
use crate::error::{CatalogError, Result};

pub const BUNDLE_EXT: &str = "pxa";
const MANIFEST_FILE: &str = "project.json";
const CATALOG_FILE: &str = "catalog.sqlite";
const FORMAT: &str = "pixalbum-project";
const MANIFEST_VERSION: u32 = 1;
const MAX_NAME_CHARS: usize = 80;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    format: String,
    version: u32,
    name: String,
    created_ms: i64,
}

/// What the UI and MCP show about the open project.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInfo {
    pub name: String,
    pub path: String,
    pub photo_count: u32,
}

pub struct Project {
    root: PathBuf,
    name: String,
    catalog: Catalog,
}

impl Project {
    /// Creates `<parent>/<name>.pxa`. The parent folder is created if needed.
    pub fn create(parent: &Path, name: &str) -> Result<Self> {
        let name = name.trim();
        if name.is_empty() {
            return Err(CatalogError::InvalidName("Give the project a name.".into()));
        }
        if name.chars().count() > MAX_NAME_CHARS {
            return Err(CatalogError::InvalidName(format!(
                "Keep the project name under {MAX_NAME_CHARS} characters."
            )));
        }
        let root = parent.join(format!("{}.{BUNDLE_EXT}", folder_name(name)));
        if root.exists() {
            return Err(CatalogError::Exists(format!(
                "A project folder named \"{}\" already exists in {}. Choose another name or open it.",
                root.file_name().unwrap_or_default().to_string_lossy(),
                parent.display()
            )));
        }
        fs::create_dir_all(&root)?;
        let manifest = Manifest {
            format: FORMAT.into(),
            version: MANIFEST_VERSION,
            name: name.into(),
            created_ms: now_ms(),
        };
        let json = serde_json::to_vec_pretty(&manifest)
            .map_err(|e| CatalogError::Manifest(e.to_string()))?;
        fs::write(root.join(MANIFEST_FILE), json)?;
        let catalog = Catalog::open(&root.join(CATALOG_FILE))?;
        tracing::info!(path = %root.display(), "project created");
        Ok(Self {
            root,
            name: name.into(),
            catalog,
        })
    }

    /// Opens a project from its `.pxa` folder (or the `project.json` inside it).
    pub fn open(path: &Path) -> Result<Self> {
        let root = if path.file_name().is_some_and(|n| n == MANIFEST_FILE) {
            path.parent().unwrap_or(path).to_path_buf()
        } else {
            path.to_path_buf()
        };
        let manifest_path = root.join(MANIFEST_FILE);
        if !manifest_path.is_file() {
            return Err(CatalogError::NotAProject(format!(
                "{} is not a PixAlbum project: it has no {MANIFEST_FILE}.",
                root.display()
            )));
        }
        let bytes = fs::read(&manifest_path)?;
        let manifest: Manifest = serde_json::from_slice(strip_bom(&bytes))
            .map_err(|e| CatalogError::Manifest(e.to_string()))?;
        if manifest.format != FORMAT {
            return Err(CatalogError::NotAProject(format!(
                "{} is not a PixAlbum project.",
                root.display()
            )));
        }
        if manifest.version > MANIFEST_VERSION {
            return Err(CatalogError::TooNew {
                found: manifest.version,
                known: MANIFEST_VERSION,
            });
        }
        let catalog = Catalog::open(&root.join(CATALOG_FILE))?;
        tracing::info!(path = %root.display(), "project opened");
        Ok(Self {
            root,
            name: manifest.name,
            catalog,
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    pub fn catalog_mut(&mut self) -> &mut Catalog {
        &mut self.catalog
    }

    pub fn catalog_path(&self) -> PathBuf {
        self.root.join(CATALOG_FILE)
    }

    pub fn info(&self) -> Result<ProjectInfo> {
        Ok(ProjectInfo {
            name: self.name.clone(),
            path: self.root.to_string_lossy().into_owned(),
            photo_count: self.catalog.photo_count()?,
        })
    }
}

/// A safe folder name for a project: characters Windows forbids become `-`, no trailing dots or
/// spaces, and reserved device names (CON, NUL, COM1…) get a leading underscore.
pub fn folder_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .collect();
    let cleaned = cleaned.trim().trim_end_matches(['.', ' ']).to_string();
    if cleaned.is_empty() {
        return "Untitled".into();
    }
    let upper = cleaned.to_ascii_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((upper.starts_with("COM") || upper.starts_with("LPT"))
            && upper.len() == 4
            && upper.as_bytes()[3].is_ascii_digit());
    if reserved {
        format!("_{cleaned}")
    } else {
        cleaned
    }
}

/// Folder names of common sync clients. A catalog open in such a folder can be corrupted when the
/// client syncs its database files mid-write. The UI keeps the same list for its warning.
const CLOUD_SYNC_MARKERS: [&str; 5] = ["onedrive", "dropbox", "google drive", "icloud", "box sync"];

/// True when the path sits inside a known cloud-sync folder.
pub fn looks_cloud_synced(path: &Path) -> bool {
    path.components().any(|c| {
        let part = c.as_os_str().to_string_lossy().to_lowercase();
        CLOUD_SYNC_MARKERS.iter().any(|m| part.starts_with(m))
    })
}

/// Drops a UTF-8 byte-order mark, which some Windows editors add and `serde_json` rejects.
pub(crate) fn strip_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)
}

pub(crate) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_then_open_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::create(dir.path(), "  Anu & Rahul Wedding ").unwrap();
        assert!(project.root().ends_with("Anu & Rahul Wedding.pxa"));
        assert!(project.root().join("project.json").is_file());
        assert!(project.catalog_path().is_file());
        let root = project.root().to_path_buf();
        drop(project);

        let reopened = Project::open(&root).unwrap();
        let info = reopened.info().unwrap();
        assert_eq!(info.name, "Anu & Rahul Wedding");
        assert_eq!(info.photo_count, 0);
        // Opening via the manifest file works too.
        drop(reopened);
        assert!(Project::open(&root.join("project.json")).is_ok());
    }

    #[test]
    fn opens_a_manifest_saved_with_a_byte_order_mark() {
        let dir = tempfile::tempdir().unwrap();
        let root = Project::create(dir.path(), "Sangeet")
            .unwrap()
            .root()
            .to_path_buf();
        let manifest = root.join("project.json");
        let mut bytes = b"\xEF\xBB\xBF".to_vec();
        bytes.extend(fs::read(&manifest).unwrap());
        fs::write(&manifest, bytes).unwrap();
        assert_eq!(Project::open(&root).unwrap().name(), "Sangeet");
    }

    #[test]
    fn refuses_to_overwrite_an_existing_project() {
        let dir = tempfile::tempdir().unwrap();
        Project::create(dir.path(), "Reception").unwrap();
        assert!(matches!(
            Project::create(dir.path(), "Reception"),
            Err(CatalogError::Exists(_))
        ));
    }

    #[test]
    fn rejects_empty_names_and_plain_folders() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(
            Project::create(dir.path(), "   "),
            Err(CatalogError::InvalidName(_))
        ));
        assert!(matches!(
            Project::open(dir.path()),
            Err(CatalogError::NotAProject(_))
        ));
    }

    #[test]
    fn folder_names_are_safe_on_windows() {
        assert_eq!(folder_name("Mehndi: Day 1/2"), "Mehndi- Day 1-2");
        assert_eq!(folder_name("Party..."), "Party");
        assert_eq!(folder_name("con"), "_con");
        assert_eq!(folder_name("COM3"), "_COM3");
        assert_eq!(folder_name("Comet"), "Comet");
        assert_eq!(folder_name("???"), "---");
        assert_eq!(folder_name(" . "), "Untitled");
    }

    #[test]
    fn spots_cloud_sync_folders() {
        assert!(looks_cloud_synced(Path::new(
            r"C:\Users\a\OneDrive\Documents"
        )));
        assert!(looks_cloud_synced(Path::new(
            r"C:\Users\a\OneDrive - Studio\Documents"
        )));
        assert!(looks_cloud_synced(Path::new("/Users/a/Dropbox/Shoots")));
        assert!(!looks_cloud_synced(Path::new(r"D:\Shoots\Wedding")));
        assert!(!looks_cloud_synced(Path::new(r"C:\Users\a\Documents")));
    }
}
