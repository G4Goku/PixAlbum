use std::fs;

use album_catalog::{Catalog, missing_count, photo_files};
use album_imaging::testkit;
use album_jobs::{JobHandle, JobKind, Jobs};

use super::*;
use crate::import::{ImportOptions, import};

fn job() -> JobHandle {
    Jobs::new(|_| {}).start(JobKind::Import, 0, "test")
}

/// Three photos imported from `<dir>/shoot`, with no cache.
fn imported(dir: &Path) -> Catalog {
    let shoot = dir.join("shoot");
    fs::create_dir_all(shoot.join("day2")).unwrap();
    fs::write(shoot.join("A.jpg"), testkit::jpeg(60, 40, 1)).unwrap();
    fs::write(shoot.join("B.jpg"), testkit::jpeg(60, 40, 2)).unwrap();
    fs::write(shoot.join("day2/C.jpg"), testkit::jpeg(40, 60, 3)).unwrap();
    let mut catalog = Catalog::open(&dir.join("catalog.sqlite")).unwrap();
    let opts = ImportOptions {
        sources: vec![shoot],
        recursive: true,
        cache_dir: None,
    };
    import(&mut catalog, &opts, &job(), |_| {}).unwrap();
    catalog
}

fn names(catalog: &Catalog, dir: &Path) -> Vec<String> {
    let mut out: Vec<_> = photo_files(catalog.conn())
        .unwrap()
        .iter()
        .map(|f| {
            let path = f.path();
            let rel = path.strip_prefix(dir).unwrap();
            rel.to_string_lossy().replace('\\', "/")
        })
        .collect();
    out.sort();
    out
}

#[test]
fn check_finds_moved_folders_and_files_that_come_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut catalog = imported(dir.path());
    let cancel = CancelToken::new();
    let all_there = check_files(&mut catalog, &cancel).unwrap();
    assert_eq!(
        all_there,
        FileCheck {
            checked: 3,
            missing: 0,
            changed: 0
        }
    );

    // The shoot folder is moved (or its drive unplugged).
    fs::rename(dir.path().join("shoot"), dir.path().join("moved")).unwrap();
    let gone = check_files(&mut catalog, &cancel).unwrap();
    assert_eq!(
        gone,
        FileCheck {
            checked: 3,
            missing: 3,
            changed: 3
        }
    );

    // It comes back.
    fs::rename(dir.path().join("moved"), dir.path().join("shoot")).unwrap();
    let back = check_files(&mut catalog, &cancel).unwrap();
    assert_eq!(
        back,
        FileCheck {
            checked: 3,
            missing: 0,
            changed: 3
        }
    );
}

#[test]
fn relink_finds_moved_and_renamed_photos_by_fingerprint() {
    let dir = tempfile::tempdir().unwrap();
    let mut catalog = imported(dir.path());
    let new_home = dir.path().join("backup/wedding");
    fs::create_dir_all(new_home.join("sub")).unwrap();
    fs::rename(dir.path().join("shoot/A.jpg"), new_home.join("renamed.jpg")).unwrap();
    fs::rename(
        dir.path().join("shoot/day2/C.jpg"),
        new_home.join("sub/C.jpg"),
    )
    .unwrap();
    fs::remove_file(dir.path().join("shoot/B.jpg")).unwrap();
    // A different photo with B's name must not be taken for B.
    fs::write(new_home.join("B.jpg"), testkit::jpeg(64, 40, 9)).unwrap();
    let before = fs::read(new_home.join("renamed.jpg")).unwrap();

    check_files(&mut catalog, &CancelToken::new()).unwrap();
    assert_eq!(missing_count(catalog.conn()).unwrap(), 3);

    let summary = relink(&mut catalog, &dir.path().join("backup"), &job()).unwrap();
    assert_eq!(
        summary,
        RelinkSummary {
            found: 2,
            still_missing: 1,
            cancelled: false
        }
    );
    assert_eq!(
        summary.message(),
        "Found 2 of 3 missing photos; 1 still missing"
    );
    assert_eq!(
        names(&catalog, dir.path()),
        [
            "backup/wedding/renamed.jpg",
            "backup/wedding/sub/C.jpg",
            "shoot/B.jpg"
        ]
    );
    assert_eq!(missing_count(catalog.conn()).unwrap(), 1);
    // Relinking only reads.
    assert_eq!(fs::read(new_home.join("renamed.jpg")).unwrap(), before);
}

#[test]
fn relink_messages() {
    let m = |found, still_missing, cancelled| {
        RelinkSummary {
            found,
            still_missing,
            cancelled,
        }
        .message()
    };
    assert_eq!(m(0, 0, false), "No photos are missing");
    assert_eq!(m(1200, 0, false), "Found all 1,200 missing photos");
    assert_eq!(
        m(0, 4, false),
        "None of the 4 missing photos are in that folder"
    );
    assert_eq!(
        m(1, 3, true),
        "Search stopped: Found 1 of 4 missing photos; 3 still missing"
    );
}
