//! Where generated images live: `<app cache>/previews/<fp[..2]>/<fp>_{e,t,p}.jpg`.
//! Keyed by fingerprint, shared by all projects, and safe to delete (it is rebuilt).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CachedImage {
    /// The small JPEG embedded in the photo's EXIF.
    Embedded,
    /// Grid thumbnail (256 px).
    Thumb,
    /// Loupe preview (2048 px).
    Preview,
}

pub fn cache_path(root: &Path, fp: &str, image: CachedImage) -> PathBuf {
    let suffix = match image {
        CachedImage::Embedded => "e",
        CachedImage::Thumb => "t",
        CachedImage::Preview => "p",
    };
    root.join(fp.get(..2).unwrap_or("__"))
        .join(format!("{fp}_{suffix}.jpg"))
}

/// Writes through a temporary file and a rename, so a crash never leaves a half-written image
/// that would then be served as if it were complete.
pub fn write_atomically(path: &Path, bytes: &[u8]) -> io::Result<()> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!("{}.{n}.tmp", std::process::id()));
    fs::write(&tmp, bytes)?;
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(err) => {
            let _ = fs::remove_file(&tmp);
            // Another thread wrote the same image first: that is fine.
            if path.is_file() { Ok(()) } else { Err(err) }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_sharded_by_fingerprint() {
        let p = cache_path(Path::new("/c"), "ab12cd", CachedImage::Thumb);
        assert_eq!(p, Path::new("/c").join("ab").join("ab12cd_t.jpg"));
    }

    #[test]
    fn writes_whole_files_only() {
        let dir = tempfile::tempdir().unwrap();
        let path = cache_path(dir.path(), "ff00", CachedImage::Embedded);
        write_atomically(&path, b"jpeg").unwrap();
        write_atomically(&path, b"jpeg").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"jpeg");
        let leftovers = fs::read_dir(path.parent().unwrap()).unwrap().count();
        assert_eq!(leftovers, 1, "no temporary files left behind");
    }
}
