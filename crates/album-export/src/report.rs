//! The export report next to the files: `export-report.json` for tools and
//! `export-report.txt` for people (and labs). Settings, profile, every file with its size and
//! checksum, each photo's effective resolution, and preflight's warnings.

use std::fmt::Write as _;
use std::path::Path;

use album_doc::Album;
use serde::Serialize;

use crate::Error;
use crate::cover::spread_number;
use crate::encode::TiffCompression;
use crate::manifest::FileEntry;
use crate::profiles::Intent;
use crate::run::Outcome;
use crate::settings::{ExportSettings, FileKind, Split};

pub const REPORT_JSON: &str = "export-report.json";
pub const REPORT_TXT: &str = "export-report.txt";

/// Who made the export, and when.
pub struct Made<'a> {
    /// "PixAlbum 0.1.0".
    pub app: &'a str,
    /// Milliseconds since 1970 (UTC).
    pub at_ms: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Report<'a> {
    app: &'a str,
    exported: String,
    album: &'a str,
    settings: &'a ExportSettings,
    profile: &'a str,
    files: Vec<ReportFile<'a>>,
    zip: Option<&'a FileEntry>,
    photos: Vec<ReportPhoto>,
    warnings: &'a [String],
    written: u32,
    reused: u32,
    seconds: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReportFile<'a> {
    /// 1-based, as in the editor; 0 is the cover; left out for an album PDF.
    #[serde(skip_serializing_if = "Option::is_none")]
    spread: Option<usize>,
    #[serde(flatten)]
    file: &'a FileEntry,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReportPhoto {
    spread: usize,
    frame: Option<u32>,
    photo: u32,
    ppi: f64,
}

/// Writes both reports into `folder`.
pub fn write_report(
    folder: &Path,
    album: &Album,
    settings: &ExportSettings,
    outcome: &Outcome,
    warnings: &[String],
    made: &Made,
) -> Result<(), Error> {
    let mut photos: Vec<ReportPhoto> = outcome
        .photos
        .iter()
        .map(|(i, p)| ReportPhoto {
            spread: spread_number(*i).unwrap_or(0),
            frame: p.frame,
            photo: p.photo,
            ppi: p.ppi.round(),
        })
        .collect();
    photos.sort_by(|a, b| a.ppi.total_cmp(&b.ppi).then(a.spread.cmp(&b.spread)));
    let report = Report {
        app: made.app,
        exported: utc_text(made.at_ms),
        album: &album.name,
        settings,
        profile: &outcome.profile,
        files: outcome
            .files
            .iter()
            .map(|(i, f)| ReportFile {
                spread: spread_number(*i),
                file: f,
            })
            .collect(),
        zip: outcome.zip.as_ref(),
        photos,
        warnings,
        written: outcome.written,
        reused: outcome.reused,
        seconds: (outcome.seconds * 10.0).round() / 10.0,
    };
    let json = serde_json::to_vec_pretty(&report).map_err(|e| Error::Write(e.to_string()))?;
    let write = |name: &str, bytes: &[u8]| {
        album_doc::write_atomic(&folder.join(name), bytes)
            .map_err(|e| Error::Write(format!("{name}: {e}")))
    };
    write(REPORT_JSON, &json)?;
    write(REPORT_TXT, text(&report).as_bytes())
}

fn text(r: &Report) -> String {
    let s = r.settings;
    let format = match s.format {
        FileKind::Jpeg { quality } => format!("JPEG, quality {quality}, 8-bit"),
        FileKind::Tiff { bits, compression } => {
            let packing = match compression {
                TiffCompression::None => "no compression",
                TiffCompression::Lzw => "LZW compression",
                TiffCompression::Deflate => "Deflate compression",
            };
            format!("TIFF, {bits}-bit, {packing}")
        }
        FileKind::Png { bits } => format!("PNG, {bits}-bit"),
        FileKind::Pdf { quality } => format!("PDF/X-4, pages as JPEG quality {quality}"),
    };
    let intent = match s.intent {
        Intent::Relative => "relative colorimetric with black-point compensation",
        Intent::Perceptual => "perceptual",
    };
    let split = match (s.split == Split::Pages, s.is_pdf()) {
        (true, false) => "one file per page",
        (false, false) => "one file per spread",
        (true, true) => "a PDF page per album page",
        (false, true) => "a PDF page per spread",
    };
    let mut out = String::new();
    let _ = writeln!(out, "PixAlbum export report\r\n");
    let _ = writeln!(out, "Album:     {}\r", r.album);
    let _ = writeln!(out, "Exported:  {} with {}\r", r.exported, r.app);
    let _ = writeln!(out, "Files:     {format}, {} DPI, {split}\r", s.dpi);
    let _ = writeln!(out, "Colour:    {} ({intent})\r", r.profile);
    let _ = writeln!(
        out,
        "Made:      {} written, {} unchanged from the last export, {} s\r\n",
        r.written, r.reused, r.seconds
    );
    let _ = writeln!(out, "Files (BLAKE3 checksums)\r");
    for f in &r.files {
        let f = f.file;
        let what = match f.pages {
            Some(1) => format!("1 page, {} x {} px", f.width, f.height),
            Some(n) => format!("{n} pages, up to {} x {} px", f.width, f.height),
            None => format!("{} x {} px", f.width, f.height),
        };
        let _ = writeln!(
            out,
            "  {}  {what}  {}  {}\r",
            f.name,
            size_text(f.bytes),
            f.blake3
        );
    }
    if let Some(z) = r.zip {
        let _ = writeln!(out, "  {}  {}  {}\r", z.name, size_text(z.bytes), z.blake3);
    }
    let _ = writeln!(
        out,
        "\r\nPhotos, lowest resolution first (pixels per printed inch)\r"
    );
    for p in &r.photos {
        let place = p
            .frame
            .map_or_else(|| "background".to_owned(), |f| format!("frame {f}"));
        let spread = match p.spread {
            0 => "Cover".to_owned(),
            n => format!("Spread {n}"),
        };
        let _ = writeln!(
            out,
            "  {spread}, {place}, photo {}: {} PPI\r",
            p.photo, p.ppi
        );
    }
    if r.photos.is_empty() {
        let _ = writeln!(out, "  (no photos)\r");
    }
    let _ = writeln!(out, "\r\nWarnings\r");
    for w in r.warnings {
        let _ = writeln!(out, "  {w}\r");
    }
    if r.warnings.is_empty() {
        let _ = writeln!(out, "  (none)\r");
    }
    out
}

fn size_text(bytes: u64) -> String {
    let mb = bytes as f64 / 1e6;
    if mb >= 10.0 {
        format!("{mb:.0} MB")
    } else if mb >= 0.1 {
        format!("{mb:.1} MB")
    } else {
        format!("{} KB", bytes.div_ceil(1000))
    }
}

/// A moment in UTC, to the second.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Utc {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
}

/// "2026-12-24 12:31 UTC".
fn utc_text(ms: f64) -> String {
    let t = utc(ms);
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02} UTC",
        t.year, t.month, t.day, t.hour, t.minute
    )
}

/// Milliseconds since 1970 as a UTC date and time.
pub(crate) fn utc(ms: f64) -> Utc {
    let secs = (ms / 1000.0).floor() as i64;
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    Utc {
        year,
        month,
        day,
        hour: rest / 3600,
        minute: rest % 3600 / 60,
        second: rest % 60,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_sizes_read_well() {
        assert_eq!(utc_text(0.0), "1970-01-01 00:00 UTC");
        assert_eq!(utc_text(1_798_115_460_000.0), "2026-12-24 12:31 UTC");
        assert_eq!(utc_text(951_782_400_000.0), "2000-02-29 00:00 UTC");
        assert_eq!(size_text(32_123_456), "32 MB");
        assert_eq!(size_text(1_234_567), "1.2 MB");
        assert_eq!(size_text(4_321), "5 KB");
    }
}
