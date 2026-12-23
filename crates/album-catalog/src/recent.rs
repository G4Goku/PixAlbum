//! The recent-projects list, kept as a small JSON file in the app's config folder.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::Result;
use crate::project::{now_ms, strip_bom};

const MAX_ITEMS: usize = 10;

/// A recent project as the UI sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RecentProject {
    pub name: String,
    pub path: String,
    /// Milliseconds since 1970. A float so it crosses into TypeScript as a plain number.
    pub opened_ms: f64,
    /// Whether the project folder is still there (checked when the list is read).
    pub exists: bool,
}

/// A recent project as stored on disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entry {
    name: String,
    path: String,
    opened_ms: i64,
}

pub struct RecentList {
    file: PathBuf,
    items: Vec<Entry>,
}

impl RecentList {
    /// Loads the list. A missing or unreadable file gives an empty list, never an error.
    pub fn load(file: PathBuf) -> Self {
        let items = match fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(strip_bom(&bytes)).unwrap_or_else(|err| {
                tracing::warn!(%err, "recent-projects file is unreadable; starting fresh");
                Vec::new()
            }),
            Err(_) => Vec::new(),
        };
        Self { file, items }
    }

    pub fn items(&self) -> Vec<RecentProject> {
        self.items
            .iter()
            .map(|item| RecentProject {
                name: item.name.clone(),
                path: item.path.clone(),
                opened_ms: item.opened_ms as f64,
                exists: Path::new(&item.path).join("project.json").is_file(),
            })
            .collect()
    }

    /// Moves a project to the top of the list (adding it if new) and saves.
    pub fn touch(&mut self, name: &str, path: &Path) -> Result<()> {
        let path = path.to_string_lossy().into_owned();
        self.items.retain(|item| item.path != path);
        self.items.insert(
            0,
            Entry {
                name: name.into(),
                path,
                opened_ms: now_ms(),
            },
        );
        self.items.truncate(MAX_ITEMS);
        self.save()
    }

    pub fn forget(&mut self, path: &str) -> Result<()> {
        self.items.retain(|item| item.path != path);
        self.save()
    }

    fn save(&self) -> Result<()> {
        if let Some(parent) = self.file.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_vec_pretty(&self.items).map_err(std::io::Error::other)?;
        // Write then rename, so a crash never leaves a half-written list.
        let tmp = self.file.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &self.file)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::project::Project;

    #[test]
    fn newest_first_without_duplicates_and_capped() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("config").join("recent-projects.json");
        let mut list = RecentList::load(file.clone());
        for i in 0..12 {
            list.touch(&format!("P{i}"), &dir.path().join(format!("p{i}")))
                .unwrap();
        }
        list.touch("P3", &dir.path().join("p3")).unwrap();
        let names: Vec<_> = RecentList::load(file)
            .items()
            .into_iter()
            .map(|i| i.name)
            .collect();
        assert_eq!(names.len(), MAX_ITEMS);
        assert_eq!(names[0], "P3");
        assert_eq!(names.iter().filter(|n| *n == "P3").count(), 1);
    }

    #[test]
    fn reports_missing_folders_and_forgets_them() {
        let dir = tempfile::tempdir().unwrap();
        let project = Project::create(dir.path(), "Haldi").unwrap();
        let mut list = RecentList::load(dir.path().join("recent.json"));
        list.touch("Haldi", project.root()).unwrap();
        list.touch("Gone", &dir.path().join("gone.pxa")).unwrap();
        let items = list.items();
        assert!(!items[0].exists && items[1].exists);
        list.forget(&items[0].path).unwrap();
        assert_eq!(list.items().len(), 1);
    }

    #[test]
    fn a_damaged_file_gives_an_empty_list() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("recent.json");
        fs::write(&file, b"{ not json").unwrap();
        assert!(RecentList::load(file).items().is_empty());
    }
}
