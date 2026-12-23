//! Import: find photos, read each once (fingerprint, EXIF, XMP), and add them to the catalog in
//! small batches so the library fills in while the import runs. Originals are only read; the
//! embedded thumbnails go to the app's cache.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use album_catalog::{Camera, Catalog, CatalogError, NewPhoto, PhotoWriter};
use album_imaging::{ScanError, Scanned, scan};
use album_jobs::{CancelToken, JobHandle};

use crate::cache::{CachedImage, cache_path, write_atomically};
use crate::error::Result;
use crate::walk::{Candidate, walk};

/// Parallel readers. Import is mostly waiting on the disk; more threads thrash hard drives.
const READERS: usize = 4;
const BATCH_SIZE: u32 = 200;
const BATCH_TIME: Duration = Duration::from_millis(500);

#[derive(Debug, Clone)]
pub struct ImportOptions {
    /// Folders and/or single files.
    pub sources: Vec<PathBuf>,
    pub recursive: bool,
    /// The preview cache root; embedded thumbnails are saved there when set.
    pub cache_dir: Option<PathBuf>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ImportSummary {
    pub added: u32,
    /// Already in the project (same fingerprint, or same folder and name).
    pub duplicates: u32,
    /// Photos we cannot read yet, by kind ("HEIC", "RAW").
    pub not_yet: BTreeMap<&'static str, u32>,
    pub failed: u32,
    pub cancelled: bool,
}

impl ImportSummary {
    /// One line for the status bar, e.g. "2,031 added, 12 already in the project".
    pub fn message(&self) -> String {
        let files = |n: u32| if n == 1 { "file" } else { "files" };
        let mut parts = vec![format!("{} added", grouped(self.added))];
        if self.duplicates > 0 {
            parts.push(format!(
                "{} already in the project",
                grouped(self.duplicates)
            ));
        }
        for (what, &n) in &self.not_yet {
            parts.push(format!(
                "{} {what} {} not supported yet",
                grouped(n),
                files(n)
            ));
        }
        if self.failed > 0 {
            parts.push(format!(
                "{} {} could not be read",
                grouped(self.failed),
                files(self.failed)
            ));
        }
        let text = parts.join(", ");
        let found = self.added + self.duplicates + self.failed + self.not_yet.values().sum::<u32>();
        if self.cancelled {
            format!("Import stopped: {text}")
        } else if found == 0 {
            "No photos found there".to_string()
        } else {
            text
        }
    }
}

/// Imports into `catalog`, reporting progress on `job`. `on_batch` receives the project's photo
/// count after each committed batch.
pub fn import(
    catalog: &mut Catalog,
    opts: &ImportOptions,
    job: &JobHandle,
    mut on_batch: impl FnMut(u32),
) -> Result<ImportSummary> {
    let cancel = job.cancel_token();
    job.set_message("Looking for photos");
    let found = walk(&opts.sources, opts.recursive, &cancel);
    let mut summary = ImportSummary {
        not_yet: found.not_yet.clone(),
        ..ImportSummary::default()
    };
    job.set_total(found.photos.len() as u32);
    job.set_message("Importing photos");

    if !found.photos.is_empty() {
        let next = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            let (tx, rx) = sync_channel(64);
            for _ in 0..READERS.min(found.photos.len()) {
                let tx = tx.clone();
                let (next, photos, cancel) = (&next, &found.photos, &cancel);
                let cache = opts.cache_dir.as_deref();
                scope.spawn(move || read_photos(next, photos, cancel, cache, &tx));
            }
            drop(tx);
            // `rx` is dropped when this returns, even on error, which stops the readers.
            write_photos(catalog, &found.photos, rx, job, &mut summary, &mut on_batch)
        })?;
    }
    summary.cancelled = cancel.is_cancelled();
    Ok(summary)
}

struct Item {
    index: usize,
    result: std::result::Result<Scanned, ScanError>,
    thumb_cached: bool,
}

fn read_photos(
    next: &AtomicUsize,
    photos: &[Candidate],
    cancel: &CancelToken,
    cache: Option<&Path>,
    tx: &SyncSender<Item>,
) {
    loop {
        let index = next.fetch_add(1, Ordering::Relaxed);
        if index >= photos.len() || cancel.is_cancelled() {
            return;
        }
        let candidate = &photos[index];
        let mut result = scan(&candidate.path, candidate.sidecar.as_deref());
        let thumb_cached = match &mut result {
            Ok(scanned) => cache_embedded_thumb(cache, scanned),
            Err(_) => false,
        };
        if tx
            .send(Item {
                index,
                result,
                thumb_cached,
            })
            .is_err()
        {
            return;
        }
    }
}

/// Moves the EXIF thumbnail out of `scanned` (so it is not held in memory) into the cache.
fn cache_embedded_thumb(cache: Option<&Path>, scanned: &mut Scanned) -> bool {
    let thumb = scanned.exif.as_mut().and_then(|e| e.thumbnail.take());
    let (Some(cache), Some(bytes)) = (cache, thumb) else {
        return false;
    };
    let path = cache_path(cache, &scanned.fp, CachedImage::Embedded);
    if path.is_file() {
        return true;
    }
    match write_atomically(&path, &bytes) {
        Ok(()) => true,
        Err(err) => {
            tracing::warn!(%err, "could not cache an embedded thumbnail");
            false
        }
    }
}

fn write_photos(
    catalog: &mut Catalog,
    photos: &[Candidate],
    rx: Receiver<Item>,
    job: &JobHandle,
    summary: &mut ImportSummary,
    on_batch: &mut impl FnMut(u32),
) -> Result<()> {
    let imported_ms = now_ms();
    let mut writer = PhotoWriter::default();
    // Readers finish out of order; photos are written in file order so ids follow the shoot.
    let mut waiting = BTreeMap::new();
    let mut next_index = 0;
    let mut in_batch = 0;
    let mut last_commit = Instant::now();
    let mut tx = catalog.begin_write()?;
    for item in rx {
        waiting.insert(item.index, item);
        while let Some(item) = waiting.remove(&next_index) {
            let path = &photos[next_index].path;
            next_index += 1;
            match item.result {
                Ok(scanned) => {
                    let photo = new_photo(path, scanned, item.thumb_cached, imported_ms);
                    match writer.insert(&tx, &photo)? {
                        Some(_) => summary.added += 1,
                        None => summary.duplicates += 1,
                    }
                }
                Err(ScanError::NotYet(what)) => *summary.not_yet.entry(what).or_default() += 1,
                Err(err) => {
                    summary.failed += 1;
                    tracing::warn!(path = %path.display(), %err, "photo not imported");
                }
            }
            job.advance(1);
            in_batch += 1;
        }
        if in_batch >= BATCH_SIZE || (in_batch > 0 && last_commit.elapsed() >= BATCH_TIME) {
            tx.commit().map_err(CatalogError::from)?;
            on_batch(catalog.photo_count()?);
            tx = catalog.begin_write()?;
            in_batch = 0;
            last_commit = Instant::now();
        }
    }
    tx.commit().map_err(CatalogError::from)?;
    if in_batch > 0 {
        on_batch(catalog.photo_count()?);
    }
    Ok(())
}

fn new_photo(path: &Path, s: Scanned, thumb_cached: bool, imported_ms: i64) -> NewPhoto {
    let exif = s.exif.unwrap_or_default();
    let has_camera = exif.make.is_some() || exif.model.is_some();
    let camera = has_camera.then_some(Camera {
        make: exif.make,
        model: exif.model,
        serial: exif.serial,
    });
    let (rating, flag) = match s.xmp.rating {
        Some(r) if r < 0 => (0, -1),
        Some(r) => (r.min(5) as u8, 0),
        None => (0, 0),
    };
    let text = |p: Option<&std::ffi::OsStr>| p.map(|s| s.to_string_lossy().into_owned());
    NewPhoto {
        folder: text(path.parent().map(Path::as_os_str)).unwrap_or_default(),
        name: text(path.file_name()).unwrap_or_default(),
        size: s.size,
        mtime_ms: s.mtime_ms,
        fp: s.fp,
        format: s.format.as_str().to_string(),
        width: s.width,
        height: s.height,
        orientation: exif.orientation,
        captured_ms: exif.captured_ms,
        camera,
        lens: exif.lens,
        iso: exif.iso,
        shutter: exif.shutter,
        aperture: exif.aperture,
        focal: exif.focal,
        rating,
        label: s.xmp.label,
        flag,
        keywords: s.xmp.keywords,
        preview_state: u8::from(thumb_cached),
        imported_ms,
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

/// 2031 → "2,031". The status bar is not localised yet.
pub(crate) fn grouped(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
#[path = "import_tests.rs"]
mod tests;
