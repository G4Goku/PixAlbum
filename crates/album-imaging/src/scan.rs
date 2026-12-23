//! Everything import needs from one photo, from a single read of its head and tail.

use std::fs::{self, File};
use std::io::{self, BufReader, Cursor};
use std::path::Path;

use crate::exif_info::{self, ExifInfo};
use crate::fingerprint;
use crate::format::{self, Format, Kind};
use crate::jpeg;
use crate::xmp::{self, XmpInfo};

#[derive(Debug, Clone)]
pub struct Scanned {
    pub size: u64,
    pub mtime_ms: i64,
    pub fp: String,
    /// The format the content really has, whatever the file name says.
    pub format: Format,
    /// As stored, before EXIF orientation.
    pub width: u32,
    pub height: u32,
    pub exif: Option<ExifInfo>,
    /// Sidecar values over embedded ones.
    pub xmp: XmpInfo,
}

#[derive(Debug, thiserror::Error)]
pub enum ScanError {
    #[error("{0}")]
    Io(#[from] io::Error),
    #[error("{0} files are not supported yet")]
    NotYet(&'static str),
    #[error("not a readable photo")]
    Unreadable,
}

/// Reads a photo's fingerprint, size in pixels, EXIF and XMP. `sidecar` is its `.xmp` file, if
/// any. Opens files read-only.
pub fn scan(path: &Path, sidecar: Option<&Path>) -> Result<Scanned, ScanError> {
    let sample = fingerprint::sample(path)?;
    let format = match format::sniff(&sample.head) {
        Some(Kind::Photo(format)) => format,
        Some(Kind::NotYet(what)) => return Err(ScanError::NotYet(what)),
        _ => return Err(ScanError::Unreadable),
    };
    let exif = exif_info::read(&sample.head);
    let (width, height) =
        dimensions(path, format, &sample.head, exif.as_ref()).ok_or(ScanError::Unreadable)?;

    let embedded = match format {
        Format::Jpeg => jpeg::xmp_packet(&sample.head).map(xmp::parse),
        _ => None,
    };
    let from_sidecar = sidecar.and_then(read_sidecar);
    let xmp = from_sidecar
        .unwrap_or_default()
        .or(embedded.unwrap_or_default());

    Ok(Scanned {
        size: sample.size,
        mtime_ms: sample.mtime_ms,
        fp: sample.fp,
        format,
        width,
        height,
        exif,
        xmp,
    })
}

fn read_sidecar(path: &Path) -> Option<XmpInfo> {
    match fs::read_to_string(path) {
        Ok(text) => Some(xmp::parse(text.trim_start_matches('\u{feff}'))),
        Err(err) => {
            tracing::debug!(%err, path = %path.display(), "sidecar unreadable");
            None
        }
    }
}

fn dimensions(
    path: &Path,
    format: Format,
    head: &[u8],
    exif: Option<&ExifInfo>,
) -> Option<(u32, u32)> {
    match format {
        Format::Jpeg => jpeg::dimensions(&mut Cursor::new(head)).or_else(|| {
            // The frame header lies past the first 128 KB: walk the file's segment headers.
            let mut file = BufReader::new(File::open(path).ok()?);
            jpeg::dimensions(&mut file)
        }),
        Format::Png => {
            let ihdr = head.get(12..24)?;
            if &ihdr[..4] != b"IHDR" {
                return None;
            }
            let w = u32::from_be_bytes(ihdr[4..8].try_into().ok()?);
            let h = u32::from_be_bytes(ihdr[8..12].try_into().ok()?);
            (w > 0 && h > 0).then_some((w, h))
        }
        Format::Tiff | Format::Webp => {
            if let Some(e) = exif
                && let (Some(w), Some(h)) = (e.width, e.height)
                && w > 0
                && h > 0
            {
                return Some((w, h));
            }
            image::ImageReader::new(BufReader::new(File::open(path).ok()?))
                .with_guessed_format()
                .ok()?
                .into_dimensions()
                .ok()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{self, ExifSpec};

    #[test]
    fn scans_a_jpeg_with_exif_and_a_sidecar() {
        let dir = tempfile::tempdir().unwrap();
        let photo = dir.path().join("DSC_0001.JPG");
        let spec = ExifSpec {
            date: Some("2026:12:20 18:30:00"),
            model: Some("X-T5"),
            ..ExifSpec::default()
        };
        let jpeg = testkit::with_exif(&testkit::jpeg(40, 30, 5), &spec);
        let jpeg = testkit::with_xmp(&jpeg, &testkit::xmp_packet(Some(2), Some("Blue"), &[]));
        std::fs::write(&photo, &jpeg).unwrap();
        let sidecar = dir.path().join("DSC_0001.xmp");
        std::fs::write(&sidecar, testkit::xmp_packet(Some(5), None, &["Stage"])).unwrap();

        let s = scan(&photo, Some(&sidecar)).unwrap();
        assert_eq!((s.format, s.width, s.height), (Format::Jpeg, 40, 30));
        assert_eq!(s.exif.unwrap().model.as_deref(), Some("X-T5"));
        assert_eq!(s.xmp.rating, Some(5), "sidecar wins");
        assert_eq!(
            s.xmp.label.as_deref(),
            Some("blue"),
            "embedded fills the gap"
        );
        assert_eq!(s.size, jpeg.len() as u64);
    }

    #[test]
    fn reports_heic_under_a_jpg_name_and_garbage() {
        let dir = tempfile::tempdir().unwrap();
        let heic = dir.path().join("IMG_1.jpg");
        std::fs::write(&heic, b"\0\0\0\x18ftypheic\0\0\0\0mif1heic").unwrap();
        assert!(matches!(scan(&heic, None), Err(ScanError::NotYet("HEIC"))));
        let junk = dir.path().join("junk.jpg");
        std::fs::write(&junk, b"definitely not a photo").unwrap();
        assert!(matches!(scan(&junk, None), Err(ScanError::Unreadable)));
        assert!(matches!(
            scan(&dir.path().join("missing.jpg"), None),
            Err(ScanError::Io(_))
        ));
    }
}
