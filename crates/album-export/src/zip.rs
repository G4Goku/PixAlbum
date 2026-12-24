//! Packing export files into one zip, stored without compression (JPEG and TIFF are compressed
//! already, and labs unpack faster).

use std::fs::File;
use std::io::{BufWriter, copy};
use std::path::{Path, PathBuf};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::Error;

/// Writes `files` (name inside the zip, path on disk) into a new zip at `path`.
pub fn zip_files(path: &Path, files: &[(String, PathBuf)]) -> Result<(), Error> {
    let fail = |e: zip::result::ZipError| Error::Write(e.to_string());
    let io = |e: std::io::Error| Error::Write(e.to_string());
    let mut zip = ZipWriter::new(BufWriter::new(File::create(path).map_err(io)?));
    for (name, file) in files {
        let size = std::fs::metadata(file).map_err(io)?.len();
        let options = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .large_file(size >= u64::from(u32::MAX));
        zip.start_file(name.as_str(), options).map_err(fail)?;
        copy(&mut File::open(file).map_err(io)?, &mut zip).map_err(io)?;
    }
    zip.finish().map_err(fail)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_go_in_whole_and_uncompressed() {
        let dir = tempfile::tempdir().unwrap();
        let (a, b) = (dir.path().join("a.jpg"), dir.path().join("b.tif"));
        std::fs::write(&a, b"first file").unwrap();
        std::fs::write(&b, vec![7u8; 5000]).unwrap();
        let out = dir.path().join("album.zip");
        zip_files(
            &out,
            &[("Album_01.jpg".into(), a), ("Album_02.tif".into(), b)],
        )
        .unwrap();

        let mut archive = zip::ZipArchive::new(File::open(&out).unwrap()).unwrap();
        assert_eq!(archive.len(), 2);
        let mut first = archive.by_name("Album_01.jpg").unwrap();
        assert_eq!(first.compression(), CompressionMethod::Stored);
        let mut text = String::new();
        std::io::Read::read_to_string(&mut first, &mut text).unwrap();
        assert_eq!(text, "first file");
        drop(first);
        assert_eq!(archive.by_name("Album_02.tif").unwrap().size(), 5000);
    }
}
