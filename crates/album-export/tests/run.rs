//! The export run end to end on the parity album: files, names, manifest, resume, cancel,
//! pages, zip, selection, missing photos and the report.

mod support;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use album_doc::Album;
use album_export::Error;
use album_export::compose::device;
use album_export::encode::TiffCompression;
use album_export::manifest::{MANIFEST, Manifest};
use album_export::report::{Made, REPORT_JSON, REPORT_TXT, write_report};
use album_export::run::{Export, Limits, Outcome, Progress, run};
use album_export::settings::{ExportSettings, FileKind, Split};
use album_export::source::{Source, Sources};
use support::{Fixture, album};

const LIMITS: Limits = Limits {
    threads: 4,
    memory: 1 << 30,
    band_bytes: 1 << 20,
};

fn fonts_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts")
}

/// The preset's settings at 76.2 DPI (3 px/mm), so the spreads are small; the cover has its
/// own test.
fn settings(album: &Album) -> ExportSettings {
    ExportSettings {
        dpi: 76,
        cover: false,
        ..ExportSettings::for_album(album)
    }
}

#[test]
fn the_cover_is_one_more_file_at_its_sheet_size_and_resumes() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("Parity");
    let mut album = album();
    let s = ExportSettings {
        cover: true,
        ..settings(&album)
    };
    let n = album.spreads.len() as u32;
    let first = export(&album, &s, &folder, &()).unwrap();
    assert_eq!((first.written, first.reused), (n + 1, 0));
    let (at, cover) = first.files.last().unwrap();
    assert_eq!(*at, album_export::cover::COVER);
    assert_eq!(cover.name, "Parity_cover.jpg");
    let view = album.cover_view().unwrap();
    let d = device(&view, s.px_per_mm());
    assert_eq!((cover.width, cover.height), (d.width, d.height));
    assert!(
        d.width > device(&album, s.px_per_mm()).width,
        "wider than a spread"
    );
    // The same again reuses everything; a new spine draws only the cover again.
    let again = export(&album, &s, &folder, &()).unwrap();
    assert_eq!((again.written, again.reused), (0, n + 1));
    let mut spec = album.cover.as_ref().unwrap().spec.clone();
    spec.spine_mm = Some(20.0);
    album_doc::apply(&mut album, &album_doc::Edit::SetCoverSpec { spec }).unwrap();
    let wider = export(&album, &s, &folder, &()).unwrap();
    assert_eq!((wider.written, wider.reused), (1, n));
    let (_, cover) = wider.files.last().unwrap();
    assert!(cover.width > d.width);
    // Spreads only: the cover's file stays where it is.
    let spreads_only = export(&album, &settings(&album), &folder, &()).unwrap();
    assert_eq!(spreads_only.files.len(), n as usize);
    assert!(folder.join("Parity_cover.jpg").exists());
    // A removed cover is cleared from the folder on the next whole export.
    album_doc::apply(&mut album, &album_doc::Edit::RemoveCover).unwrap();
    let removed = export(&album, &s, &folder, &()).unwrap();
    assert!(
        removed.removed.iter().any(|f| f == "Parity_cover.jpg"),
        "{:?}",
        removed.removed
    );
    assert!(!folder.join("Parity_cover.jpg").exists());
}

fn export(
    album: &Album,
    settings: &ExportSettings,
    folder: &Path,
    progress: &dyn Progress,
) -> Result<Outcome, Error> {
    let fonts = fonts_dir();
    let job = Export {
        album,
        settings,
        folder,
        sources: &Fixture,
        fonts_dir: Some(&fonts),
        looks: &album_doc::Looks::builtin(),
        fonts: &album_doc::CustomFonts::bundled(),
        limits: LIMITS,
    };
    run(&job, progress)
}

fn names(outcome: &Outcome) -> Vec<String> {
    outcome.files.iter().map(|(_, f)| f.name.clone()).collect()
}

#[test]
fn an_export_writes_every_spread_once_and_resumes() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("Parity");
    let mut album = album();
    let s = settings(&album);
    let n = album.spreads.len() as u32;
    let first = export(&album, &s, &folder, &()).unwrap();
    assert_eq!((first.written, first.reused), (n, 0));
    let expected: Vec<String> = (1..=n).map(|i| format!("Parity_{i:02}.jpg")).collect();
    assert_eq!(names(&first), expected);
    let d = device(&album, s.px_per_mm());
    for (_, f) in &first.files {
        let img = image::open(folder.join(&f.name)).unwrap();
        assert_eq!(
            (img.width(), img.height(), f.width, f.height),
            (d.width, d.height, d.width, d.height)
        );
        assert_eq!(
            f.blake3,
            blake3::hash(&std::fs::read(folder.join(&f.name)).unwrap())
                .to_hex()
                .to_string()
        );
    }
    assert_eq!(first.profile, "sRGB IEC61966-2.1");
    assert!(
        first
            .photos
            .iter()
            .any(|(i, p)| *i == 2 && p.photo == 1 && p.ppi > 0.0)
    );

    let again = export(&album, &s, &folder, &()).unwrap();
    assert_eq!((again.written, again.reused), (0, n), "nothing changed");
    assert_eq!(again.files, first.files);

    album.spreads[2].elements.pop();
    let edited = export(&album, &s, &folder, &()).unwrap();
    assert_eq!(
        (edited.written, edited.reused),
        (1, n - 1),
        "only the edited spread"
    );
    assert_ne!(edited.files[2].1.blake3, first.files[2].1.blake3);

    album.spreads.pop();
    let last = format!("Parity_{n:02}.jpg");
    let shorter = export(&album, &s, &folder, &()).unwrap();
    assert_eq!(
        shorter.removed,
        vec![last.clone()],
        "the deleted spread's file goes"
    );
    assert!(!folder.join(&last).exists());
    assert_eq!(Manifest::load(&folder).unwrap().spreads.len() as u32, n - 1);
}

/// Cancels once `after` spreads are done.
struct CancelAfter {
    after: usize,
    done: AtomicUsize,
}

impl Progress for CancelAfter {
    fn is_cancelled(&self) -> bool {
        self.done.load(Ordering::Relaxed) >= self.after
    }
    fn spread_done(&self) {
        self.done.fetch_add(1, Ordering::Relaxed);
    }
}

#[test]
fn a_cancelled_export_keeps_its_finished_spreads() {
    let dir = tempfile::tempdir().unwrap();
    let album = album();
    let s = settings(&album);
    let fonts = fonts_dir();
    let one = Limits {
        threads: 1,
        ..LIMITS
    };
    let job = Export {
        album: &album,
        settings: &s,
        folder: dir.path(),
        sources: &Fixture,
        fonts_dir: Some(&fonts),
        looks: &album_doc::Looks::builtin(),
        fonts: &album_doc::CustomFonts::bundled(),
        limits: one,
    };
    let cancel = CancelAfter {
        after: 3,
        done: AtomicUsize::new(0),
    };
    assert!(matches!(run(&job, &cancel), Err(Error::Cancelled)));
    assert_eq!(Manifest::load(dir.path()).unwrap().spreads.len(), 3);
    let leftovers = std::fs::read_dir(dir.path())
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".part")
        })
        .count();
    assert_eq!(leftovers, 0, "no half-written files");
    let resumed = run(&job, &()).unwrap();
    assert_eq!(
        (resumed.written, resumed.reused),
        (album.spreads.len() as u32 - 3, 3)
    );
}

#[test]
fn pages_zip_and_a_selection() {
    let dir = tempfile::tempdir().unwrap();
    let album = album();
    let picked = vec![album.spreads[2].id, album.spreads[9].id];
    let s = ExportSettings {
        format: FileKind::Tiff {
            bits: 16,
            compression: TiffCompression::Lzw,
        },
        split: Split::Pages,
        zip: true,
        spreads: picked,
        ..settings(&album)
    };
    let out = export(&album, &s, dir.path(), &()).unwrap();
    // Page numbers run through the album: spread 3 holds pages 5 and 6.
    assert_eq!(
        names(&out),
        [
            "Parity_03_05.tif",
            "Parity_03_06.tif",
            "Parity_10_19.tif",
            "Parity_10_20.tif"
        ]
    );
    let half = device(&album, s.px_per_mm()).width / 2;
    assert!(out.files.iter().all(|(_, f)| f.width.abs_diff(half) <= 1));
    let tiff = image::open(dir.path().join("Parity_03_05.tif")).unwrap();
    assert_eq!(tiff.color(), image::ColorType::Rgb16);
    let zip = out.zip.as_ref().unwrap();
    assert_eq!(zip.name, "Parity.zip");
    let archive =
        zip::ZipArchive::new(std::fs::File::open(dir.path().join(&zip.name)).unwrap()).unwrap();
    let mut inside: Vec<String> = archive
        .file_names()
        .map(|n| n.unwrap().into_owned())
        .collect();
    inside.sort_unstable();
    assert_eq!(inside, names(&out));

    // Without the zip, the old one goes.
    let unzipped = export(&album, &ExportSettings { zip: false, ..s }, dir.path(), &()).unwrap();
    assert_eq!(
        (unzipped.reused, unzipped.removed.clone()),
        (2, vec!["Parity.zip".to_owned()])
    );
}

/// The fixture without photo 2.
struct WithoutTwo;

impl Sources for WithoutTwo {
    fn source(&self, photo: u32) -> Option<Source> {
        (photo != 2).then(|| Fixture.source(photo)).flatten()
    }
}

#[test]
fn a_missing_original_stops_the_export_and_keeps_what_was_done() {
    let dir = tempfile::tempdir().unwrap();
    let album = album();
    let s = settings(&album);
    let fonts = fonts_dir();
    let one = Limits {
        threads: 1,
        ..LIMITS
    };
    let job = Export {
        album: &album,
        settings: &s,
        folder: dir.path(),
        sources: &WithoutTwo,
        fonts_dir: Some(&fonts),
        looks: &album_doc::Looks::builtin(),
        fonts: &album_doc::CustomFonts::bundled(),
        limits: one,
    };
    assert!(matches!(run(&job, &()), Err(Error::Missing(2))));
    // Spreads 1 and 2 have no photos; spread 3 is the first to use photo 2.
    assert_eq!(Manifest::load(dir.path()).unwrap().spreads.len(), 2);
}

#[test]
fn the_report_lists_files_photos_and_warnings() {
    let dir = tempfile::tempdir().unwrap();
    let album = album();
    let s = ExportSettings {
        spreads: vec![album.spreads[2].id],
        ..settings(&album)
    };
    let out = export(&album, &s, dir.path(), &()).unwrap();
    let warnings = vec!["Spread 3: text is in the gutter".to_owned()];
    write_report(
        dir.path(),
        &album,
        &s,
        &out,
        &warnings,
        &Made {
            app: "PixAlbum 0.1.0",
            at_ms: 1_798_115_460_000.0,
        },
    )
    .unwrap();
    let txt = std::fs::read_to_string(dir.path().join(REPORT_TXT)).unwrap();
    for part in [
        "Album:     Parity",
        "2026-12-24 12:31 UTC with PixAlbum 0.1.0",
        "JPEG, quality 98, 8-bit, 76 DPI",
        "Parity_03.jpg",
        "Spread 3, frame",
        "PPI",
        "text is in the gutter",
    ] {
        assert!(txt.contains(part), "{part:?} in\n{txt}");
    }
    let json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.path().join(REPORT_JSON)).unwrap()).unwrap();
    assert_eq!(json["files"][0]["name"], "Parity_03.jpg");
    assert_eq!(json["files"][0]["spread"], 3);
    assert_eq!(json["photos"].as_array().unwrap().len(), 4);
    assert!(dir.path().join(MANIFEST).is_file());
}
