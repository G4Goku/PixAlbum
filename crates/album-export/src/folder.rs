//! The export folder: choosing one that holds no one else's files, removing files an earlier
//! export wrote and this one no longer has, and the zip.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use album_doc::Album;

use crate::Error;
use crate::encode::{Format, Picture, encode};
use crate::manifest::{FileEntry, MANIFEST, checksum, still_there};
use crate::naming::safe;
use crate::zip::zip_files;

/// Where an export to `base` goes: `base` when it is new, empty or an earlier export's folder;
/// otherwise `base (2)`, `base (3)`…, so files PixAlbum did not write are never mixed in.
pub fn export_folder(base: &Path) -> PathBuf {
    let usable = |p: &Path| match std::fs::read_dir(p) {
        Err(_) => !p.exists(),
        Ok(mut entries) => entries.next().is_none() || p.join(MANIFEST).is_file(),
    };
    if usable(base) {
        return base.to_path_buf();
    }
    let name = base
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    (2..)
        .map(|n| base.with_file_name(format!("{name} ({n})")))
        .find(|p| usable(p))
        .expect("a free name")
}

/// Deletes earlier files the export wrote (still at their recorded length) unless `keep`
/// names them. Returns their names.
pub(crate) fn remove_files(folder: &Path, files: &[FileEntry], keep: &[&str]) -> Vec<String> {
    files
        .iter()
        .filter(|f| !keep.contains(&f.name.as_str()) && still_there(folder, f))
        .filter(|f| std::fs::remove_file(folder.join(&f.name)).is_ok())
        .map(|f| f.name.clone())
        .collect()
}

/// Writes one picture as `name` (a path inside `folder`) through a part file beside it, renamed
/// when complete.
pub(crate) fn write_picture(
    folder: &Path,
    name: &str,
    picture: &Picture,
    format: Format,
    icc: &[u8],
    dpi: u32,
) -> Result<FileEntry, Error> {
    let path = folder.join(name);
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let part = path.with_file_name(format!(".{file_name}.part"));
    let written = (|| {
        let mut out = BufWriter::with_capacity(
            1 << 20,
            File::create(&part).map_err(|e| Error::Write(e.to_string()))?,
        );
        encode(picture, format, icc, dpi, &mut out)?;
        out.flush().map_err(|e| Error::Write(e.to_string()))?;
        drop(out);
        std::fs::rename(&part, &path).map_err(|e| Error::Write(e.to_string()))
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&part);
        return Err(match e {
            Error::Write(m) => Error::Write(format!("{name}: {m}")),
            e => e,
        });
    }
    let bytes = std::fs::metadata(&path)
        .map_err(|e| Error::Write(format!("{name}: {e}")))?
        .len();
    Ok(FileEntry {
        name: name.to_owned(),
        width: picture.width,
        height: picture.height,
        bytes,
        blake3: checksum(&path)?,
        pages: None,
    })
}

/// Puts the export's files, in album order, into `<album>.zip`.
pub(crate) fn make_zip(
    folder: &Path,
    album: &Album,
    files: &[(usize, FileEntry)],
) -> Result<FileEntry, Error> {
    let name = format!("{}.zip", safe(&album.name));
    let path = folder.join(&name);
    let entries: Vec<(String, PathBuf)> = files
        .iter()
        .map(|(_, f)| (f.name.clone(), folder.join(&f.name)))
        .collect();
    zip_files(&path, &entries)?;
    let bytes = std::fs::metadata(&path)
        .map_err(|e| Error::Write(format!("{name}: {e}")))?
        .len();
    Ok(FileEntry {
        name,
        width: 0,
        height: 0,
        bytes,
        blake3: checksum(&path)?,
        pages: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_never_mix_with_other_files() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("Album");
        assert_eq!(export_folder(&base), base, "new");
        std::fs::create_dir(&base).unwrap();
        assert_eq!(export_folder(&base), base, "empty");
        std::fs::write(base.join("notes.txt"), b"mine").unwrap();
        assert_eq!(
            export_folder(&base),
            dir.path().join("Album (2)"),
            "someone else's files"
        );
        std::fs::write(base.join(MANIFEST), b"{}").unwrap();
        assert_eq!(export_folder(&base), base, "an earlier export");
    }
}
