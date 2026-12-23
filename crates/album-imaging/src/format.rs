//! Which files are photos we can read, which are photos we cannot read yet, and which to ignore.

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Format {
    Jpeg,
    Png,
    Tiff,
    Webp,
}

impl Format {
    /// The value stored in the catalog's `photos.format` column.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Jpeg => "jpeg",
            Self::Png => "png",
            Self::Tiff => "tiff",
            Self::Webp => "webp",
        }
    }
}

/// What a file is, judged by its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Photo(Format),
    /// A photo format this version cannot read yet; the name says which ("HEIC", "RAW").
    NotYet(&'static str),
    /// An XMP sidecar next to a photo.
    Sidecar,
    Other,
}

const RAW: &[&str] = &[
    "3fr", "arw", "cr2", "cr3", "crw", "dng", "erf", "iiq", "kdc", "mos", "mrw", "nef", "nrw",
    "orf", "pef", "raf", "rw2", "rwl", "sr2", "srf", "srw", "x3f",
];

pub fn classify(path: &Path) -> Kind {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return Kind::Other;
    };
    let ext = ext.to_ascii_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" | "jpe" | "jfif" => Kind::Photo(Format::Jpeg),
        "png" => Kind::Photo(Format::Png),
        "tif" | "tiff" => Kind::Photo(Format::Tiff),
        "webp" => Kind::Photo(Format::Webp),
        "heic" | "heif" | "hif" => Kind::NotYet("HEIC"),
        "avif" => Kind::NotYet("AVIF"),
        "xmp" => Kind::Sidecar,
        e if RAW.contains(&e) => Kind::NotYet("RAW"),
        _ => Kind::Other,
    }
}

/// What the first bytes say a file really is. Phones sometimes save HEIC or PNG data under a
/// `.jpg` name; the content wins over the name.
pub fn sniff(head: &[u8]) -> Option<Kind> {
    if head.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(Kind::Photo(Format::Jpeg));
    }
    if head.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(Kind::Photo(Format::Png));
    }
    if head.starts_with(b"II*\0") || head.starts_with(b"MM\0*") {
        return Some(Kind::Photo(Format::Tiff));
    }
    if head.len() >= 12 && &head[0..4] == b"RIFF" && &head[8..12] == b"WEBP" {
        return Some(Kind::Photo(Format::Webp));
    }
    if head.len() >= 12 && &head[4..8] == b"ftyp" {
        let brand = &head[8..12];
        if matches!(brand, b"avif" | b"avis") {
            return Some(Kind::NotYet("AVIF"));
        }
        if matches!(
            brand,
            b"heic" | b"heix" | b"hevc" | b"hevx" | b"heim" | b"heis" | b"mif1" | b"msf1"
        ) {
            return Some(Kind::NotYet("HEIC"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_by_extension_case_insensitively() {
        assert_eq!(
            classify(Path::new("a/IMG_1.JPG")),
            Kind::Photo(Format::Jpeg)
        );
        assert_eq!(classify(Path::new("b.tif")), Kind::Photo(Format::Tiff));
        assert_eq!(classify(Path::new("c.HEIC")), Kind::NotYet("HEIC"));
        assert_eq!(classify(Path::new("d.NEF")), Kind::NotYet("RAW"));
        assert_eq!(classify(Path::new("e.xmp")), Kind::Sidecar);
        assert_eq!(classify(Path::new("notes.txt")), Kind::Other);
        assert_eq!(classify(Path::new("README")), Kind::Other);
    }

    #[test]
    fn sniffs_the_real_format() {
        assert_eq!(
            sniff(&[0xFF, 0xD8, 0xFF, 0xE1]),
            Some(Kind::Photo(Format::Jpeg))
        );
        assert_eq!(sniff(b"\0\0\0\x18ftypheic\0\0"), Some(Kind::NotYet("HEIC")));
        assert_eq!(
            sniff(b"RIFF\0\0\0\0WEBPVP8 "),
            Some(Kind::Photo(Format::Webp))
        );
        assert_eq!(sniff(b"hello"), None);
    }
}
