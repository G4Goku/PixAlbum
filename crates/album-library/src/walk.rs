//! Finds the photos to import under the folders (or files) the user chose.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use album_catalog::BUNDLE_EXT;
use album_imaging::{Kind, classify};
use album_jobs::CancelToken;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub path: PathBuf,
    /// The photo's `.xmp` sidecar (`IMG_1.xmp` or `IMG_1.jpg.xmp`), if there is one.
    pub sidecar: Option<PathBuf>,
}

#[derive(Debug, Default)]
pub struct Found {
    /// In folder order, then name order.
    pub photos: Vec<Candidate>,
    /// Photos we cannot read yet, by kind ("HEIC", "RAW").
    pub not_yet: BTreeMap<&'static str, u32>,
}

pub fn walk(roots: &[PathBuf], recursive: bool, cancel: &CancelToken) -> Found {
    let mut found = Found::default();
    let mut seen = HashSet::new();
    let mut stack = Vec::new();
    for root in roots {
        match fs::metadata(root) {
            Ok(meta) if meta.is_dir() => stack.push(root.clone()),
            Ok(meta) if meta.is_file() => add_file(&mut found, &mut seen, root, None),
            Ok(_) => {}
            Err(err) => tracing::warn!(%err, path = %root.display(), "cannot read import source"),
        }
    }
    stack.reverse(); // so the first chosen folder is walked first

    while let Some(dir) = stack.pop() {
        if cancel.is_cancelled() {
            break;
        }
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(err) => {
                tracing::warn!(%err, path = %dir.display(), "cannot read folder");
                continue;
            }
        };
        let mut files = Vec::new();
        let mut subdirs = Vec::new();
        let mut sidecars = HashMap::new();
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if skip_name(&name) {
                continue;
            }
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            // Symlinked folders are not followed (they can loop); symlinked files are fine.
            if kind.is_dir() {
                if recursive && !is_bundle(&path) {
                    subdirs.push(path);
                }
            } else if kind.is_file() || (kind.is_symlink() && path.is_file()) {
                match classify(&path) {
                    Kind::Sidecar => {
                        sidecars.insert(name.to_lowercase(), path);
                    }
                    Kind::Other => {}
                    _ => files.push(path),
                }
            }
        }
        files.sort();
        subdirs.sort();
        for file in &files {
            add_file(&mut found, &mut seen, file, Some(&sidecars));
        }
        stack.extend(subdirs.into_iter().rev());
    }
    found
}

fn add_file(
    found: &mut Found,
    seen: &mut HashSet<PathBuf>,
    path: &Path,
    sidecars: Option<&HashMap<String, PathBuf>>,
) {
    if !seen.insert(path.to_path_buf()) {
        return; // chosen twice, e.g. a folder and its subfolder
    }
    match classify(path) {
        Kind::Photo(_) => found.photos.push(Candidate {
            path: path.to_path_buf(),
            sidecar: sidecar_for(path, sidecars),
        }),
        Kind::NotYet(what) => *found.not_yet.entry(what).or_default() += 1,
        Kind::Sidecar | Kind::Other => {}
    }
}

/// Looks up `IMG_1.xmp` (Lightroom, Capture One) or `IMG_1.jpg.xmp` (darktable) in the folder
/// listing. A file chosen on its own has no listing, so it is checked on disk.
fn sidecar_for(path: &Path, sidecars: Option<&HashMap<String, PathBuf>>) -> Option<PathBuf> {
    let name = path.file_name()?.to_string_lossy().to_lowercase();
    let stem = path.file_stem()?.to_string_lossy().to_lowercase();
    let wanted = [format!("{stem}.xmp"), format!("{name}.xmp")];
    match sidecars {
        Some(listing) => wanted.iter().find_map(|w| listing.get(w).cloned()),
        None => {
            let dir = path.parent()?;
            wanted.iter().map(|w| dir.join(w)).find(|p| p.is_file())
        }
    }
}

/// Hidden files (including macOS `._` copies on memory cards) and Windows system folders.
fn skip_name(name: &str) -> bool {
    name.starts_with('.')
        || name.starts_with('$')
        || name.eq_ignore_ascii_case("System Volume Information")
}

fn is_bundle(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(BUNDLE_EXT))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, b"x").unwrap();
    }

    #[test]
    fn finds_photos_and_sidecars_and_skips_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        for name in [
            "B.jpg",
            "A.JPG",
            "A.xmp",
            "C.png",
            "C.png.xmp",
            "D.HEIC",
            "E.NEF",
            "._A.JPG",
            ".hidden.jpg",
            "notes.txt",
            "day2/F.jpg",
            "Old.pxa/G.jpg",
            "$RECYCLE.BIN/H.jpg",
        ] {
            touch(&root.join(name));
        }

        let flat = walk(&[root.to_path_buf()], false, &CancelToken::new());
        let names: Vec<_> = flat
            .photos
            .iter()
            .map(|c| c.path.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["A.JPG", "B.jpg", "C.png"]);
        assert_eq!(flat.photos[0].sidecar, Some(root.join("A.xmp")));
        assert_eq!(flat.photos[1].sidecar, None);
        assert_eq!(flat.photos[2].sidecar, Some(root.join("C.png.xmp")));
        assert_eq!(flat.not_yet.get("HEIC"), Some(&1));
        assert_eq!(flat.not_yet.get("RAW"), Some(&1));

        let deep = walk(
            &[root.to_path_buf(), root.join("day2")],
            true,
            &CancelToken::new(),
        );
        assert_eq!(
            deep.photos.len(),
            4,
            "day2/F.jpg once; .pxa and $RECYCLE.BIN skipped"
        );
    }

    #[test]
    fn accepts_single_files_and_stops_when_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("solo.jpg");
        touch(&photo);
        touch(&dir.path().join("solo.xmp"));
        let found = walk(std::slice::from_ref(&photo), false, &CancelToken::new());
        assert_eq!(found.photos[0].sidecar, Some(dir.path().join("solo.xmp")));

        let cancel = CancelToken::new();
        cancel.cancel();
        assert!(
            walk(&[dir.path().to_path_buf()], true, &cancel)
                .photos
                .is_empty()
        );
    }
}
