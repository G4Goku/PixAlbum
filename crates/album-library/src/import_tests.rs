use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use album_catalog::Catalog;
use album_imaging::testkit::{self, ExifSpec};
use album_jobs::{JobHandle, JobKind, Jobs};

use super::*;

/// A shoot folder like a memory card dump, made at test time.
fn make_shoot(root: &Path) {
    let canon = |date| ExifSpec {
        date: Some(date),
        make: Some("Canon"),
        model: Some("EOS R6"),
        serial: Some("123"),
        thumbnail: true,
        ..ExifSpec::default()
    };
    let one = testkit::with_exif(&testkit::jpeg(60, 40, 1), &canon("2026:12:20 10:00:00"));
    let two = testkit::with_xmp(
        &testkit::with_exif(&testkit::jpeg(60, 40, 2), &canon("2026:12:20 09:00:00")),
        &testkit::xmp_packet(Some(-1), None, &[]),
    );
    let three = testkit::jpeg(40, 60, 3);
    let write = |name: &str, bytes: &[u8]| {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    };
    write("IMG_0001.JPG", &one);
    write(
        "IMG_0001.xmp",
        testkit::xmp_packet(Some(4), None, &["Bride"]).as_bytes(),
    );
    write("IMG_0002.JPG", &two);
    write("IMG_0003.jpg", &three);
    write("day2/IMG_0001.JPG", &one); // the same photo copied twice
    write("IMG_0004.HEIC", b"heic");
    write("IMG_0005.jpg", b"\0\0\0\x18ftypheic\0\0\0\0mif1heic"); // HEIC under a .jpg name
    write("broken.jpg", b"\xFF\xD8\xFF not really a jpeg");
    write("._IMG_0001.JPG", b"macOS resource fork");
    write("notes.txt", b"call the couple");
}

fn job() -> JobHandle {
    Jobs::new(|_| {}).start(JobKind::Import, 0, "test")
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    out
}

#[test]
fn imports_a_shoot_and_leaves_the_originals_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let shoot = dir.path().join("shoot");
    make_shoot(&shoot);
    let before = snapshot(&shoot);
    let cache = dir.path().join("cache");
    let mut catalog = Catalog::open(&dir.path().join("catalog.sqlite")).unwrap();
    let opts = ImportOptions {
        sources: vec![shoot.clone()],
        recursive: true,
        cache_dir: Some(cache.clone()),
    };
    let mut batches = Vec::new();
    let summary = import(&mut catalog, &opts, &job(), |n| batches.push(n)).unwrap();

    let expected = ImportSummary {
        added: 3,
        duplicates: 1,
        not_yet: BTreeMap::from([("HEIC", 2)]),
        failed: 1,
        cancelled: false,
    };
    assert_eq!(summary, expected);
    assert_eq!(
        summary.message(),
        "3 added, 1 already in the project, 2 HEIC files not supported yet, 1 file could not be read"
    );
    assert_eq!(batches.last(), Some(&3));
    assert_eq!(
        snapshot(&shoot),
        before,
        "originals and their folder are unchanged"
    );
    check_rows(catalog.conn(), &cache);

    // Importing again finds everything already there.
    let again = import(&mut catalog, &opts, &job(), |_| {}).unwrap();
    assert_eq!((again.added, again.duplicates), (0, 4));
}

fn check_rows(conn: &rusqlite::Connection, cache: &Path) {
    type Row = (String, u8, i8, u8, Option<i64>, Option<i64>);
    let mut stmt = conn
        .prepare("SELECT name, rating, flag, preview_state, captured_ms, taken_ms FROM photos ORDER BY id")
        .unwrap();
    let rows: Vec<Row> = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        })
        .unwrap()
        .map(|r| r.unwrap())
        .collect();
    let names: Vec<_> = rows.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(
        names,
        ["IMG_0001.JPG", "IMG_0002.JPG", "IMG_0003.jpg"],
        "file order"
    );
    assert_eq!(
        (rows[0].1, rows[0].2, rows[0].3),
        (4, 0, 1),
        "sidecar rating, cached thumb"
    );
    assert_eq!(
        (rows[1].1, rows[1].2),
        (0, -1),
        "XMP rating -1 means rejected"
    );
    assert_eq!(
        rows[0].4,
        album_imaging::naive_ms(2026, 12, 20, 10, 0, 0, 0)
    );
    assert_eq!(rows[0].4, rows[0].5, "no camera offset yet");
    assert_eq!(
        (rows[2].3, rows[2].4),
        (0, None),
        "no EXIF: no thumb, no time"
    );

    let keyword: String = conn
        .query_row(
            "SELECT k.name FROM keywords k JOIN photo_keywords pk ON pk.keyword_id = k.id",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(keyword, "Bride");
    let fp: String = conn
        .query_row(
            "SELECT fp FROM photos WHERE name = 'IMG_0001.JPG'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(cache_path(cache, &fp, CachedImage::Embedded).is_file());
}

#[test]
fn a_cancelled_import_adds_nothing_more() {
    let dir = tempfile::tempdir().unwrap();
    make_shoot(dir.path());
    let mut catalog = Catalog::open_in_memory().unwrap();
    let job = job();
    job.cancel_token().cancel();
    let opts = ImportOptions {
        sources: vec![dir.path().to_path_buf()],
        recursive: true,
        cache_dir: None,
    };
    let summary = import(&mut catalog, &opts, &job, |_| {}).unwrap();
    assert!(summary.cancelled);
    assert_eq!(summary.added, 0);
    assert!(summary.message().starts_with("Import stopped"));
}

#[test]
fn summary_messages_read_well() {
    assert_eq!(ImportSummary::default().message(), "No photos found there");
    let big = ImportSummary {
        added: 2031,
        ..ImportSummary::default()
    };
    assert_eq!(big.message(), "2,031 added");
    assert_eq!(grouped(1_234_567), "1,234,567");
}
