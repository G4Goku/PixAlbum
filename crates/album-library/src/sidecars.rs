//! XMP write-back: ratings, rejects and colour labels saved to `.xmp` sidecar files next to the
//! photos, for Lightroom, Bridge and other apps. Used only when the owner turns the setting on.
//! Photos themselves are never written: only their sidecars.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc;
use std::thread;

use album_catalog::Marks;
use album_imaging::xmp_with_marks;

/// Sidecars larger than this are left alone: no real one comes close.
const MAX_SIDECAR: u64 = 4 << 20;

/// Called after a batch in which some sidecars could not be written: how many, and why the first
/// one failed.
pub type ProblemSink = Arc<dyn Fn(usize, &str) + Send + Sync>;

/// The sidecar for `photo`: an existing `IMG_1.xmp` (Lightroom, Capture One) or `IMG_1.jpg.xmp`
/// (darktable), as import reads them, or a new `IMG_1.xmp`.
pub fn sidecar_path(photo: &Path) -> PathBuf {
    let name = photo.file_name().map(|n| n.to_string_lossy().into_owned());
    let stem = photo.file_stem().map(|n| n.to_string_lossy().into_owned());
    let dir = photo.parent().unwrap_or(Path::new(""));
    let (Some(name), Some(stem)) = (name, stem) else {
        return photo.with_extension("xmp");
    };
    for candidate in [
        format!("{stem}.xmp"),
        format!("{stem}.XMP"),
        format!("{name}.xmp"),
        format!("{name}.XMP"),
    ] {
        let path = dir.join(candidate);
        if path.is_file() {
            return path;
        }
    }
    dir.join(format!("{stem}.xmp"))
}

/// Writes `marks` into the photo's sidecar, creating it if there is none. A sidecar that is not
/// XMP PixAlbum can read is left as it is. Returns the sidecar's path.
pub fn write_sidecar(photo: &Path, marks: &Marks) -> io::Result<PathBuf> {
    let path = sidecar_path(photo);
    let existing = match fs::metadata(&path) {
        Ok(meta) if meta.len() > MAX_SIDECAR => {
            return Err(io::Error::other(format!(
                "{} is too large to be a sidecar",
                path.display()
            )));
        }
        Ok(_) => Some(fs::read_to_string(&path)?),
        Err(err) if err.kind() == io::ErrorKind::NotFound => None,
        Err(err) => return Err(err),
    };
    // Bridge's convention: a rejected photo is rated -1. Picks have no XMP property.
    let rating = if marks.flag == -1 {
        -1
    } else {
        marks.rating as i8
    };
    let text = xmp_with_marks(existing.as_deref(), rating, marks.label.as_deref())
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    if existing.as_deref() != Some(text.as_str()) {
        replace(&path, text.as_bytes())?;
    }
    Ok(path)
}

/// Write to a temporary file beside `path`, then rename over it: a crash never leaves half a
/// sidecar.
fn replace(path: &Path, bytes: &[u8]) -> io::Result<()> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("xmp.pixalbum-{}-{n}.tmp", std::process::id()));
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// Writes sidecars on its own thread, in the order asked, so a slow or read-only folder never
/// holds up marking. When several changes to one photo are waiting, only the last is written.
#[derive(Clone)]
pub struct SidecarWriter {
    tx: mpsc::Sender<Vec<(PathBuf, Marks)>>,
}

impl SidecarWriter {
    pub fn start(on_problem: ProblemSink) -> io::Result<Self> {
        let (tx, rx) = mpsc::channel::<Vec<(PathBuf, Marks)>>();
        thread::Builder::new()
            .name("pixalbum-sidecars".into())
            .spawn(move || {
                while let Ok(first) = rx.recv() {
                    let mut batch = first;
                    while let Ok(more) = rx.try_recv() {
                        batch.extend(more);
                    }
                    write_batch(batch, &on_problem);
                }
            })?;
        Ok(Self { tx })
    }

    /// Queues the marks of these photos (by the original's path) for their sidecars.
    pub fn write(&self, photos: Vec<(PathBuf, Marks)>) {
        if !photos.is_empty() && self.tx.send(photos).is_err() {
            tracing::error!("the sidecar writer has stopped; sidecars were not updated");
        }
    }
}

fn write_batch(batch: Vec<(PathBuf, Marks)>, on_problem: &ProblemSink) {
    // The last marks of each photo, in the order photos were first asked for.
    let mut order: Vec<PathBuf> = Vec::new();
    let mut latest: HashMap<PathBuf, Marks> = HashMap::new();
    for (photo, marks) in batch {
        if latest.insert(photo.clone(), marks).is_none() {
            order.push(photo);
        }
    }
    let mut failed = 0;
    let mut first_error = String::new();
    for photo in order {
        let Some(marks) = latest.get(&photo) else {
            continue;
        };
        if let Err(err) = write_sidecar(&photo, marks) {
            tracing::warn!(photo = %photo.display(), %err, "could not write the XMP sidecar");
            if failed == 0 {
                first_error = format!("{}: {err}", photo.display());
            }
            failed += 1;
        }
    }
    if failed > 0 {
        on_problem(failed, &first_error);
    }
}

#[cfg(test)]
#[path = "sidecars_tests.rs"]
mod tests;
