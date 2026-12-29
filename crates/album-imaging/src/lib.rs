//! PixAlbum imaging: photo formats, fingerprints and metadata (EXIF, XMP).
//! Decoding, colour management and previews arrive with the preview pipeline.
//!
//! Everything here reads files; nothing writes to a photo or its folder.

pub mod analysis;
#[cfg(any(test, feature = "testkit"))]
pub mod degrade;
pub mod embed;
mod exif_info;
mod fingerprint;
mod format;
mod jpeg;
pub mod judge;
mod render;
pub mod sample;
mod scan;
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;
mod tiny;
mod xmp;
mod xmp_write;

pub use exif_info::{ExifInfo, naive_ms};
pub use fingerprint::{HEAD_BYTES, Sample, TAIL_BYTES, sample};
pub use format::{Format, Kind, classify, sniff};
pub use render::{PREVIEW_EDGE, RenderError, Rendered, THUMB_EDGE, fit, render, to_srgb};
pub use scan::{ScanError, Scanned, scan};
pub use tiny::tiny;
pub use xmp::{XmpInfo, parse as parse_xmp};
pub use xmp_write::{XmpWriteError, with_marks as xmp_with_marks};
