//! One read per file: its head (for metadata) and tail, hashed into a fingerprint.
//!
//! The fingerprint is BLAKE3 over the size, the first 128 KB and the last 64 KB. It finds the same
//! photo again after a copy or move (duplicates, relinking, cache keys) without reading 10 MB
//! per file. Files are opened read-only and never written.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;
use std::time::UNIX_EPOCH;

pub const HEAD_BYTES: usize = 128 * 1024;
pub const TAIL_BYTES: usize = 64 * 1024;

#[derive(Debug, Clone)]
pub struct Sample {
    pub size: u64,
    /// Last modified, milliseconds since 1970 (0 if the file system does not say).
    pub mtime_ms: i64,
    /// The first `HEAD_BYTES` (or the whole file if smaller): where EXIF and XMP live.
    pub head: Vec<u8>,
    /// 32 hex characters (128 bits of BLAKE3).
    pub fp: String,
}

pub fn sample(path: &Path) -> io::Result<Sample> {
    let mut file = File::open(path)?;
    let meta = file.metadata()?;
    let size = meta.len();
    let mtime_ms = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_millis() as i64);

    let mut head = Vec::with_capacity(HEAD_BYTES.min(size as usize));
    (&mut file).take(HEAD_BYTES as u64).read_to_end(&mut head)?;

    let mut tail = Vec::new();
    if size > HEAD_BYTES as u64 {
        let start = size
            .saturating_sub(TAIL_BYTES as u64)
            .max(HEAD_BYTES as u64);
        file.seek(SeekFrom::Start(start))?;
        file.take(TAIL_BYTES as u64).read_to_end(&mut tail)?;
    }

    Ok(Sample {
        size,
        mtime_ms,
        fp: fingerprint(size, &head, &tail),
        head,
    })
}

fn fingerprint(size: u64, head: &[u8], tail: &[u8]) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(&size.to_le_bytes());
    hasher.update(head);
    hasher.update(tail);
    hasher.finalize().to_hex()[..32].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_content_matches_and_a_changed_tail_does_not() {
        let dir = tempfile::tempdir().unwrap();
        let data: Vec<u8> = (0..400_000u32).map(|i| (i % 251) as u8).collect();
        let a = dir.path().join("a.jpg");
        let b = dir.path().join("sub-b.jpg");
        std::fs::write(&a, &data).unwrap();
        std::fs::write(&b, &data).unwrap();
        let (sa, sb) = (sample(&a).unwrap(), sample(&b).unwrap());
        assert_eq!(sa.fp, sb.fp);
        assert_eq!(sa.fp.len(), 32);
        assert_eq!(sa.size, 400_000);
        assert_eq!(sa.head.len(), HEAD_BYTES);

        let mut edited = data.clone();
        edited[399_999] ^= 0xFF; // in the tail
        std::fs::write(&b, &edited).unwrap();
        assert_ne!(sample(&b).unwrap().fp, sa.fp);
    }

    #[test]
    fn small_files_are_read_whole() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tiny.png");
        std::fs::write(&path, b"tiny").unwrap();
        let s = sample(&path).unwrap();
        assert_eq!(s.head, b"tiny");
        assert_eq!(s.size, 4);
    }
}
