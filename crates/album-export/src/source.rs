//! Decoding originals at full resolution. Originals are opened read-only.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageDecoder, ImageReader};

use crate::Error;
use crate::profiles::{ColorProfile, RgbSpace};

/// Bits per channel of the pixels an export works in: what the output file holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Depth {
    Eight,
    Sixteen,
}

/// Pixels, 8 or 16 bits a channel (16-bit values native-endian, as Skia and Little CMS read them).
#[derive(Clone, Debug, PartialEq)]
pub enum Buffer {
    U8(Vec<u8>),
    U16(Vec<u16>),
}

impl Buffer {
    pub fn depth(&self) -> Depth {
        match self {
            Buffer::U8(_) => Depth::Eight,
            Buffer::U16(_) => Depth::Sixteen,
        }
    }

    pub fn bytes(&self) -> &[u8] {
        match self {
            Buffer::U8(v) => v,
            Buffer::U16(v) => bytemuck::cast_slice(v),
        }
    }

    pub fn bytes_mut(&mut self) -> &mut [u8] {
        match self {
            Buffer::U8(v) => v,
            Buffer::U16(v) => bytemuck::cast_slice_mut(v),
        }
    }
}

/// Where a photo's original is and how it stands, from the catalog.
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    pub path: PathBuf,
    /// EXIF orientation, 1–8 (anything else counts as 1).
    pub orientation: u8,
}

/// Finds the originals of an album's photos by catalog id.
pub trait Sources: Sync {
    fn source(&self, photo: u32) -> Option<Source>;
}

/// A decoded original: RGB pixels as stored in the file (not yet turned upright).
#[derive(Debug)]
pub struct Original {
    pub width: u32,
    pub height: u32,
    pub pixels: Buffer,
    /// The embedded ICC profile, if any.
    pub icc: Option<Vec<u8>>,
}

impl Original {
    /// The profile the pixels are in: the embedded one if it is a readable RGB profile, else sRGB
    /// (what untagged photos are taken to be, and the best guess for grey or CMYK profiles).
    pub fn profile(&self) -> ColorProfile {
        self.icc
            .as_ref()
            .and_then(|icc| ColorProfile::from_icc(icc.clone()).ok())
            .unwrap_or_else(|| RgbSpace::Srgb.profile())
    }
}

/// Decodes the original at `path` to RGB at `depth`. 8-bit files widen exactly to 16 bits
/// (×257); 16-bit files keep every bit at 16. Alpha, if any, is dropped.
pub fn decode(path: &Path, depth: Depth) -> Result<Original, Error> {
    let file = File::open(path).map_err(|e| Error::Decode(format!("{}: {e}", path.display())))?;
    let reader = ImageReader::new(BufReader::new(file))
        .with_guessed_format()
        .map_err(|e| Error::Decode(e.to_string()))?;
    let mut decoder = reader
        .into_decoder()
        .map_err(|e| Error::Decode(e.to_string()))?;
    let icc = decoder.icc_profile().ok().flatten();
    let image = DynamicImage::from_decoder(decoder).map_err(|e| Error::Decode(e.to_string()))?;
    let (width, height) = (image.width(), image.height());
    let pixels = match depth {
        Depth::Eight => Buffer::U8(image.into_rgb8().into_raw()),
        Depth::Sixteen => Buffer::U16(image.into_rgb16().into_raw()),
    };
    Ok(Original {
        width,
        height,
        pixels,
        icc,
    })
}

/// Whether the orientation turns the photo on its side (width and height swap).
pub fn swaps_sides(orientation: u8) -> bool {
    matches!(orientation, 5..=8)
}

/// The photo's size once upright.
pub fn upright_size(width: u32, height: u32, orientation: u8) -> (u32, u32) {
    if swaps_sides(orientation) {
        (height, width)
    } else {
        (width, height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_8_and_16_bit_files_with_their_profile() {
        let dir = tempfile::tempdir().unwrap();
        let jpeg = album_imaging::testkit::with_icc(
            &album_imaging::testkit::jpeg(32, 20, 3),
            RgbSpace::AdobeRgb.icc(),
        );
        let path = dir.path().join("a.jpg");
        std::fs::write(&path, jpeg).unwrap();
        let o = decode(&path, Depth::Eight).unwrap();
        assert_eq!(
            (o.width, o.height, o.pixels.bytes().len()),
            (32, 20, 32 * 20 * 3)
        );
        assert_eq!(o.profile().builtin(), Some(RgbSpace::AdobeRgb));
        let wide = decode(&path, Depth::Sixteen).unwrap();
        let (Buffer::U8(a), Buffer::U16(b)) = (&o.pixels, &wide.pixels) else {
            panic!()
        };
        assert!(
            a.iter().zip(b).all(|(x, y)| u16::from(*x) * 257 == *y),
            "8-bit widens exactly"
        );

        // A 16-bit PNG keeps values an 8-bit file cannot hold.
        let png = dir.path().join("b.png");
        let values: Vec<u16> = (0..12).map(|i| 1000 + i * 3).collect();
        image::ImageBuffer::<image::Rgb<u16>, _>::from_raw(2, 2, values.clone())
            .unwrap()
            .save(&png)
            .unwrap();
        let o = decode(&png, Depth::Sixteen).unwrap();
        assert_eq!(o.pixels, Buffer::U16(values));
        assert_eq!(
            o.profile().builtin(),
            Some(RgbSpace::Srgb),
            "untagged is sRGB"
        );
    }

    #[test]
    fn a_missing_or_broken_file_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        assert!(decode(&dir.path().join("none.jpg"), Depth::Eight).is_err());
        let bad = dir.path().join("bad.jpg");
        std::fs::write(&bad, b"\xFF\xD8 not really").unwrap();
        assert!(decode(&bad, Depth::Eight).is_err());
    }

    #[test]
    fn upright_sizes() {
        assert_eq!(upright_size(6000, 4000, 1), (6000, 4000));
        assert_eq!(upright_size(6000, 4000, 6), (4000, 6000));
        assert_eq!(upright_size(6000, 4000, 0), (6000, 4000));
    }
}
