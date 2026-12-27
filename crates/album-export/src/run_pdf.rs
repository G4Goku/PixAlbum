//! The PDF end of an export: the spreads' JPEG parts (in `pdf-pages/`, kept in the manifest like
//! any spread's files) put together as `<album>.pdf`, and the cover's as `<album>_cover.pdf`.
//! A PDF whose parts have not changed is kept as it is.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use album_doc::Album;
use serde::{Deserialize, Serialize};

use crate::Error;
use crate::cover::{COVER, WHOLE};
use crate::folder::remove_files;
use crate::manifest::{FileEntry, Manifest, still_there};
use crate::naming::safe;
use crate::pdf::{Bleed, PdfMeta, PdfPage, assemble};
use crate::printer::printer_icc;
use crate::profiles::ColorProfile;
use crate::settings::ExportSettings;

/// The folder (inside the export's) holding a PDF export's page parts.
pub const PARTS: &str = "pdf-pages";

/// Bump when the PDFs would be written differently from the same parts.
const PDF_VERSION: u32 = 1;

/// What the app puts in the PDFs' Creator and Producer.
const APP: &str = concat!("PixAlbum ", env!("CARGO_PKG_VERSION"));

/// One PDF the export made, and what it was made from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfDone {
    pub key: String,
    pub file: FileEntry,
}

/// A page part's name in the export folder.
pub(crate) fn part_name(name: &str) -> String {
    format!("{PARTS}/{name}")
}

/// What the run hands over: the album and its settings, where the files are, the profile.
pub(crate) struct PdfRun<'a> {
    pub album: &'a Album,
    pub settings: &'a ExportSettings,
    pub folder: &'a Path,
    pub output: &'a ColorProfile,
}

/// Writes (or keeps) the album's PDF and the cover's from the parts in `files`, in album order.
/// Returns them in place of the parts; PDFs of an earlier export this one no longer makes go.
pub(crate) fn make_pdfs(
    run: &PdfRun,
    files: &[(usize, FileEntry)],
    manifest: &mut Manifest,
    removed: &mut Vec<String>,
    cancelled: &dyn Fn() -> bool,
) -> Result<Vec<(usize, FileEntry)>, Error> {
    let album = run.album;
    let mut intent_icc = None;
    let mut made = Vec::new();
    let groups = [
        (WHOLE, album.name.clone(), album.preset.bleed_mm),
        (
            COVER,
            format!("{}_cover", album.name),
            album.cover_view().map_or(0.0, |v| v.preset.bleed_mm),
        ),
    ];
    for (place, title, bleed_mm) in groups {
        let parts: Vec<&FileEntry> = files
            .iter()
            .filter(|(at, _)| (*at == COVER) == (place == COVER))
            .map(|(_, f)| f)
            .collect();
        if parts.is_empty() {
            continue;
        }
        let pages = pages(run.folder, files, place);
        let name = format!("{}.pdf", safe(&title));
        let key = pdf_key(run, &title, bleed_mm, &parts);
        let earlier = manifest
            .pdfs
            .iter()
            .find(|d| d.file.name == name && d.key == key && still_there(run.folder, &d.file));
        let done = match earlier {
            Some(d) => d.clone(),
            None => {
                let icc = match &intent_icc {
                    Some(icc) => icc,
                    None => intent_icc.insert(printer_icc(run.output)?),
                };
                let hash = blake3::hash(key.as_bytes());
                let meta = PdfMeta {
                    title: &title,
                    app: APP,
                    dpi: run.settings.dpi,
                    bleed_mm,
                    intent_icc: icc,
                    condition: run.output.description(),
                    at_ms: now_ms(),
                    id: hash.as_bytes()[..16].try_into().expect("16 bytes"),
                };
                let file = assemble(&run.folder.join(&name), &pages, &meta, cancelled)?;
                PdfDone { key, file }
            }
        };
        made.push((place, done));
    }
    let keep: Vec<&str> = made.iter().map(|(_, d)| d.file.name.as_str()).collect();
    let old: Vec<FileEntry> = manifest.pdfs.iter().map(|d| d.file.clone()).collect();
    removed.extend(remove_files(run.folder, &old, &keep));
    manifest.pdfs = made.iter().map(|(_, d)| d.clone()).collect();
    Ok(made.into_iter().map(|(at, d)| (at, d.file)).collect())
}

/// Removes the PDFs an earlier export made, when this one makes none.
pub(crate) fn drop_pdfs(folder: &Path, manifest: &mut Manifest, removed: &mut Vec<String>) {
    let old: Vec<FileEntry> = manifest.pdfs.drain(..).map(|d| d.file).collect();
    removed.extend(remove_files(folder, &old, &[]));
    // Gone once its parts are: an empty folder only.
    let _ = std::fs::remove_dir(folder.join(PARTS));
}

/// The pages of the album's PDF (`WHOLE`) or the cover's: a spread cut at the fold gives two
/// entries in a row, the left page and the right.
fn pages(folder: &Path, files: &[(usize, FileEntry)], place: usize) -> Vec<PdfPage> {
    let mine: Vec<&(usize, FileEntry)> = files
        .iter()
        .filter(|(at, _)| (*at == COVER) == (place == COVER))
        .collect();
    mine.iter()
        .enumerate()
        .map(|(n, (at, f))| {
            let same = |m: Option<usize>| m.and_then(|m| mine.get(m)).is_some_and(|o| o.0 == *at);
            let bleed = if same(n.checked_add(1)) {
                Bleed::LeftPage
            } else if same(n.checked_sub(1)) {
                Bleed::RightPage
            } else {
                Bleed::All
            };
            PdfPage {
                jpeg: folder.join(&f.name),
                width: f.width,
                height: f.height,
                bleed,
            }
        })
        .collect()
}

/// What a PDF depends on: its parts (by checksum, in order), title, resolution, bleed and the
/// output profile.
fn pdf_key(run: &PdfRun, title: &str, bleed_mm: f64, parts: &[&FileEntry]) -> String {
    let what = serde_json::json!({
        "version": PDF_VERSION,
        "title": title,
        "dpi": run.settings.dpi,
        "bleed": bleed_mm,
        "profile": blake3::hash(run.output.icc()).to_hex().to_string(),
        "parts": parts.iter().map(|f| (&f.name, &f.blake3)).collect::<Vec<_>>(),
    });
    blake3::hash(what.to_string().as_bytes())
        .to_hex()
        .to_string()
}

fn now_ms() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}
