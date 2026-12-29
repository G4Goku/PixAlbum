//! A PDF/X-4 export end to end on the parity album: the album's PDF and the cover's, their page
//! parts, resume, a changed spread, cancel, the zip and a switch back to JPEG.

mod support;

use std::path::{Path, PathBuf};

use album_doc::Album;
use album_export::Error;
use album_export::cover::{COVER, WHOLE};
use album_export::report::{Made, REPORT_TXT, write_report};
use album_export::run::{Export, Limits, Outcome, Progress, run};
use album_export::run_pdf::PARTS;
use album_export::settings::{ExportSettings, FileKind, Split};
use support::pdfx::check_pdfx;
use support::{Fixture, album};

const LIMITS: Limits = Limits {
    threads: 4,
    memory: 1 << 30,
    band_bytes: 1 << 20,
};

fn export(
    album: &Album,
    settings: &ExportSettings,
    folder: &Path,
    progress: &dyn Progress,
) -> Result<Outcome, Error> {
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    run(
        &Export {
            album,
            settings,
            folder,
            sources: &Fixture,
            fonts_dir: Some(&fonts),
            looks: &album_doc::Looks::builtin(),
            fonts: &album_doc::CustomFonts::bundled(),
            limits: LIMITS,
        },
        progress,
    )
}

/// PDF/X-4 at 76 DPI, so the pages are small.
fn pdf_settings(album: &Album) -> ExportSettings {
    ExportSettings {
        format: FileKind::Pdf { quality: 95 },
        dpi: 76,
        ..ExportSettings::for_album(album)
    }
}

fn parts(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(folder.join(PARTS))
        .map(|d| {
            d.map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort_unstable();
    names
}

fn modified(path: PathBuf) -> std::time::SystemTime {
    std::fs::metadata(path).unwrap().modified().unwrap()
}

#[test]
fn a_pdf_export_is_one_album_pdf_and_one_cover_pdf_and_resumes() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("Parity");
    let mut album = album();
    let s = pdf_settings(&album);
    let n = album.spreads.len();
    let first = export(&album, &s, &folder, &()).unwrap();
    assert_eq!(first.written as usize, n + 1, "every spread and the cover");
    let listed: Vec<(usize, &str)> = first
        .files
        .iter()
        .map(|(at, f)| (*at, f.name.as_str()))
        .collect();
    assert_eq!(listed, [(WHOLE, "Parity.pdf"), (COVER, "Parity_cover.pdf")]);
    assert_eq!(first.files[0].1.pages, Some(n as u32));
    assert_eq!(
        parts(&folder).len(),
        n + 1,
        "the page parts stay for the next export"
    );
    assert!(parts(&folder).contains(&"Parity_01.jpg".to_owned()));
    let made = Made {
        app: "PixAlbum test",
        at_ms: 0.0,
    };
    write_report(&folder, &album, &s, &first, &[], &made).unwrap();
    let txt = std::fs::read_to_string(folder.join(REPORT_TXT)).unwrap();
    for line in [
        "PDF/X-4, pages as JPEG quality 95, 76 DPI, a PDF page per spread",
        &format!("Parity.pdf  {n} pages, up to "),
        "Parity_cover.pdf  1 page, ",
    ] {
        assert!(txt.contains(line), "{line:?} in\n{txt}");
    }

    // The pages are the spreads' own pictures, as a JPEG export draws them.
    let pages = check_pdfx(&std::fs::read(folder.join("Parity.pdf")).unwrap());
    assert_eq!(pages.len(), n);
    let jpeg_dir = dir.path().join("JPEG");
    let as_jpeg = ExportSettings {
        format: FileKind::Jpeg { quality: 95 },
        cover: false,
        ..s.clone()
    };
    let jpegs = export(&album, &as_jpeg, &jpeg_dir, &()).unwrap();
    for (page, (_, file)) in pages.iter().zip(&jpegs.files) {
        let from_pdf = image::load_from_memory(&page.jpeg).unwrap().to_rgb8();
        let from_jpeg = image::open(jpeg_dir.join(&file.name)).unwrap().to_rgb8();
        assert_eq!(from_pdf, from_jpeg, "{}", file.name);
        let bleed_pt = (album.preset.bleed_mm * 72.0 / 25.4) as f32;
        assert!(
            (page.trim[0] - bleed_pt).abs() < 0.01,
            "trim inset by the bleed"
        );
    }
    let cover = check_pdfx(&std::fs::read(folder.join("Parity_cover.pdf")).unwrap());
    assert_eq!(cover.len(), 1);
    let wrap_pt = (album.cover_view().unwrap().preset.bleed_mm * 72.0 / 25.4) as f32;
    assert!(
        (cover[0].trim[1] - wrap_pt).abs() < 0.01,
        "the cover's trim inside its wrap"
    );

    // Again: nothing is drawn or written.
    let before = modified(folder.join("Parity.pdf"));
    let again = export(&album, &s, &folder, &()).unwrap();
    assert_eq!((again.written, again.reused as usize), (0, n + 1));
    assert_eq!(
        modified(folder.join("Parity.pdf")),
        before,
        "the PDF is kept"
    );
    assert_eq!(again.files, first.files);

    // One spread changed: its part is drawn again and the album PDF rebuilt; the cover's kept.
    let cover_before = modified(folder.join("Parity_cover.pdf"));
    let spread = album.spreads[0].id;
    album_doc::apply(
        &mut album,
        &album_doc::Edit::SetBackground {
            spread,
            background: album_doc::Background::Color {
                color: "#204060".into(),
            },
        },
    )
    .unwrap();
    let changed = export(&album, &s, &folder, &()).unwrap();
    assert_eq!(changed.written, 1);
    assert_ne!(changed.files[0].1.blake3, first.files[0].1.blake3);
    assert_eq!(modified(folder.join("Parity_cover.pdf")), cover_before);
    check_pdfx(&std::fs::read(folder.join("Parity.pdf")).unwrap());
}

#[test]
fn pdf_pages_zip_and_a_switch_back_to_jpeg() {
    let dir = tempfile::tempdir().unwrap();
    let album = album();
    let s = ExportSettings {
        split: Split::Pages,
        zip: true,
        cover: false,
        spreads: vec![album.spreads[2].id, album.spreads[9].id],
        ..pdf_settings(&album)
    };
    let out = export(&album, &s, dir.path(), &()).unwrap();
    assert_eq!(out.files.len(), 1, "no cover PDF");
    assert_eq!(
        out.files[0].1.pages,
        Some(4),
        "two spreads, cut at the fold"
    );
    let pages = check_pdfx(&std::fs::read(dir.path().join("Parity.pdf")).unwrap());
    let (left, right) = (&pages[0], &pages[1]);
    assert!(
        left.trim[0] > 0.0 && (left.trim[2] - left.media[2]).abs() < 0.01,
        "left page"
    );
    assert!(
        right.trim[0].abs() < 0.01 && right.trim[2] < right.media[2],
        "right page"
    );
    let zip = out.zip.as_ref().unwrap();
    let archive =
        zip::ZipArchive::new(std::fs::File::open(dir.path().join(&zip.name)).unwrap()).unwrap();
    let inside: Vec<String> = archive
        .file_names()
        .map(|n| n.unwrap().into_owned())
        .collect();
    assert_eq!(inside, ["Parity.pdf"]);

    // Back to JPEG: the PDF and its parts go.
    let jpeg = ExportSettings {
        format: FileKind::Jpeg { quality: 95 },
        zip: false,
        ..s
    };
    let back = export(&album, &jpeg, dir.path(), &()).unwrap();
    assert!(
        back.removed.contains(&"Parity.pdf".to_owned()),
        "{:?}",
        back.removed
    );
    assert!(!dir.path().join("Parity.pdf").exists());
    assert!(
        !dir.path().join(PARTS).exists(),
        "the parts' folder goes with them"
    );
    assert_eq!(back.files.len(), 4);
}

struct StopAtOnce;

impl Progress for StopAtOnce {
    fn is_cancelled(&self) -> bool {
        true
    }
}

#[test]
fn a_cancelled_pdf_export_writes_no_pdf() {
    let dir = tempfile::tempdir().unwrap();
    let album = album();
    let e = export(&album, &pdf_settings(&album), dir.path(), &StopAtOnce).unwrap_err();
    assert!(matches!(e, Error::Cancelled));
    assert!(!dir.path().join("Parity.pdf").exists());
}
