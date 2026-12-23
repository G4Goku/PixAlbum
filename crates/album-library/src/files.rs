//! Photo files that went missing (a drive unplugged, a folder moved or renamed) and finding them
//! again. Files are only looked at and read, never written; only the catalog changes.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use album_catalog::{
    Catalog, missing_count, missing_photos, photo_files, relink_photos, set_missing,
};
use album_imaging::sample;
use album_jobs::{CancelToken, JobHandle};

use crate::error::Result;
use crate::import::grouped;
use crate::walk::walk;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FileCheck {
    pub checked: u32,
    /// Photos missing now.
    pub missing: u32,
    /// Photos that went missing or came back since the last check.
    pub changed: u32,
}

/// Looks for every photo's file and records which are missing. A folder that is gone counts all
/// its photos missing without asking for each file, so an unplugged drive is quick to check.
/// Nothing is written when cancelled.
pub fn check_files(catalog: &mut Catalog, cancel: &CancelToken) -> Result<FileCheck> {
    let files = photo_files(catalog.conn())?;
    let mut folders: HashMap<&Path, bool> = HashMap::new();
    let (mut now_missing, mut found) = (Vec::new(), Vec::new());
    for file in &files {
        if cancel.is_cancelled() {
            return Ok(FileCheck::default());
        }
        let folder_there = *folders
            .entry(file.folder.as_path())
            .or_insert_with(|| file.folder.is_dir());
        let there = folder_there && file.path().is_file();
        match (there, file.missing) {
            (false, false) => now_missing.push(file.id),
            (true, true) => found.push(file.id),
            _ => {}
        }
    }
    let changed = (now_missing.len() + found.len()) as u32;
    if changed > 0 {
        set_missing(catalog.conn_mut(), &now_missing, &found)?;
    }
    Ok(FileCheck {
        checked: files.len() as u32,
        missing: missing_count(catalog.conn())?,
        changed,
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RelinkSummary {
    pub found: u32,
    pub still_missing: u32,
    pub cancelled: bool,
}

impl RelinkSummary {
    pub fn message(&self) -> String {
        let total = self.found + self.still_missing;
        let text = if total == 0 {
            "No photos are missing".to_string()
        } else if self.still_missing == 0 {
            format!("Found all {} missing photos", grouped(total))
        } else if self.found == 0 {
            format!(
                "None of the {} missing photos are in that folder",
                grouped(total)
            )
        } else {
            format!(
                "Found {} of {} missing photos; {} still missing",
                grouped(self.found),
                grouped(total),
                grouped(self.still_missing)
            )
        };
        if self.cancelled {
            format!("Search stopped: {text}")
        } else {
            text
        }
    }
}

/// Searches `folder` and its subfolders for the project's missing photos and points the catalog
/// at what it finds. A file counts as found when its fingerprint matches, so renamed files are
/// found too; only files of a missing photo's exact size are read (192 KB each).
pub fn relink(catalog: &mut Catalog, folder: &Path, job: &JobHandle) -> Result<RelinkSummary> {
    let missing = missing_photos(catalog.conn())?;
    if missing.is_empty() {
        return Ok(RelinkSummary::default());
    }
    job.set_message("Looking through the folder");
    let cancel = job.cancel_token();
    let candidates = walk(&[folder.to_path_buf()], true, &cancel).photos;
    job.set_total(candidates.len() as u32);
    job.set_message(format!(
        "Looking for {} missing photos",
        grouped(missing.len() as u32)
    ));

    let sizes: HashSet<u64> = missing.iter().map(|m| m.size).collect();
    let mut wanted: HashMap<&str, i64> = missing.iter().map(|m| (m.fp.as_str(), m.id)).collect();
    let mut moves: Vec<(i64, PathBuf)> = Vec::new();
    for candidate in &candidates {
        if cancel.is_cancelled() || wanted.is_empty() {
            break;
        }
        job.advance(1);
        let path = &candidate.path;
        let size_matches = std::fs::metadata(path).is_ok_and(|m| sizes.contains(&m.len()));
        if !size_matches {
            continue;
        }
        match sample(path) {
            Ok(s) => {
                if let Some(id) = wanted.remove(s.fp.as_str()) {
                    moves.push((id, path.clone()));
                }
            }
            Err(err) => {
                tracing::debug!(%err, path = %path.display(), "cannot read while relinking")
            }
        }
    }
    let found = relink_photos(catalog.conn_mut(), &moves)?;
    Ok(RelinkSummary {
        found,
        still_missing: missing.len() as u32 - found,
        cancelled: cancel.is_cancelled(),
    })
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
