//! PixAlbum imaging: photo formats, fingerprints and metadata (EXIF, XMP).
//! Decoding, colour management and previews arrive with the preview pipeline.
//!
//! Everything here reads files; nothing writes to a photo or its folder.

mod exif_info;
mod fingerprint;
mod format;
mod jpeg;
mod scan;
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;
mod xmp;

pub use exif_info::{ExifInfo, naive_ms};
pub use fingerprint::{HEAD_BYTES, Sample, TAIL_BYTES, sample};
pub use format::{Format, Kind, classify, sniff};
pub use scan::{ScanError, Scanned, scan};
pub use xmp::{XmpInfo, parse as parse_xmp};
