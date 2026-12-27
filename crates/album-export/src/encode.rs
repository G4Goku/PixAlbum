//! File writers: JPEG (4:4:4), TIFF and PNG, always with the ICC profile and the resolution.

use std::borrow::Cow;
use std::io::{Seek, Write};

use jpeg_encoder::{ColorType, PixelDensity, SamplingFactor};
use tiff::encoder::{Compression, Predictor, Rational, TiffEncoder, TiffValue, colortype};
use tiff::tags::{ResolutionUnit, Tag, Type};

use crate::Error;
use crate::source::Buffer;

/// An RGB picture ready to encode: a spread or a page in the output space.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    /// RGB, 8 or 16 bits a channel.
    pub pixels: Buffer,
}

/// How TIFF files are compressed (both lossless).
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    specta::Type,
)]
#[serde(rename_all = "camelCase")]
pub enum TiffCompression {
    None,
    #[default]
    Lzw,
    Deflate,
}

/// The file format of an export.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Format {
    /// Baseline JPEG, no chroma subsampling, 8 bits; quality 1–100.
    Jpeg {
        quality: u8,
    },
    Tiff {
        compression: TiffCompression,
    },
    Png,
}

impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Format::Jpeg { .. } => "jpg",
            Format::Tiff { .. } => "tif",
            Format::Png => "png",
        }
    }

    /// Whether the format can hold 16 bits a channel.
    pub fn holds_16_bits(self) -> bool {
        !matches!(self, Format::Jpeg { .. })
    }
}

/// Writes `picture` as `format` with `icc` embedded (JPEG: none when empty) and `dpi` as its
/// resolution.
pub fn encode<W: Write + Seek>(
    picture: &Picture,
    format: Format,
    icc: &[u8],
    dpi: u32,
    out: W,
) -> Result<(), Error> {
    let len = picture.width as usize * picture.height as usize * 3;
    if picture.pixels.bytes().len()
        != len
            * if matches!(picture.pixels, Buffer::U16(_)) {
                2
            } else {
                1
            }
    {
        return Err(Error::Encode(
            "the picture's pixels do not match its size".into(),
        ));
    }
    match format {
        Format::Jpeg { quality } => jpeg(picture, quality, icc, dpi, out),
        Format::Tiff { compression } => tiff_file(picture, compression, icc, dpi, out),
        Format::Png => png_file(picture, icc, dpi, out),
    }
}

fn jpeg<W: Write>(
    picture: &Picture,
    quality: u8,
    icc: &[u8],
    dpi: u32,
    out: W,
) -> Result<(), Error> {
    let Buffer::U8(rgb) = &picture.pixels else {
        return Err(Error::Encode("JPEG holds 8 bits a channel".into()));
    };
    let (Ok(w), Ok(h)) = (u16::try_from(picture.width), u16::try_from(picture.height)) else {
        return Err(Error::Encode(
            "JPEG files are at most 65,535 pixels a side".into(),
        ));
    };
    let fail = |e: jpeg_encoder::EncodingError| Error::Encode(e.to_string());
    let mut encoder = jpeg_encoder::Encoder::new(out, quality.clamp(1, 100));
    encoder.set_sampling_factor(SamplingFactor::R_4_4_4);
    encoder.set_optimized_huffman_tables(true);
    encoder.set_density(PixelDensity::dpi(u16::try_from(dpi).unwrap_or(u16::MAX)));
    // A PDF's page parts carry none: the PDF names their colours.
    if !icc.is_empty() {
        encoder.add_icc_profile(icc).map_err(fail)?;
    }
    encoder.encode(rgb, w, h, ColorType::Rgb).map_err(fail)
}

fn tiff_file<W: Write + Seek>(
    picture: &Picture,
    compression: TiffCompression,
    icc: &[u8],
    dpi: u32,
    out: W,
) -> Result<(), Error> {
    let (method, predictor) = match compression {
        TiffCompression::None => (Compression::Uncompressed, Predictor::None),
        TiffCompression::Lzw => (Compression::Lzw, Predictor::Horizontal),
        TiffCompression::Deflate => (
            Compression::Deflate(Default::default()),
            Predictor::Horizontal,
        ),
    };
    let fail = |e: tiff::TiffError| Error::Encode(e.to_string());
    let mut encoder = TiffEncoder::new(out)
        .map_err(fail)?
        .with_compression(method)
        .with_predictor(predictor);
    match &picture.pixels {
        Buffer::U8(v) => tiff_image::<_, colortype::RGB8>(&mut encoder, picture, v, icc, dpi),
        Buffer::U16(v) => tiff_image::<_, colortype::RGB16>(&mut encoder, picture, v, icc, dpi),
    }
    .map_err(fail)
}

fn tiff_image<W: Write + Seek, C: colortype::ColorType>(
    encoder: &mut TiffEncoder<W>,
    picture: &Picture,
    data: &[C::Inner],
    icc: &[u8],
    dpi: u32,
) -> tiff::TiffResult<()>
where
    [C::Inner]: TiffValue,
{
    let mut image = encoder.new_image::<C>(picture.width, picture.height)?;
    image.resolution(ResolutionUnit::Inch, Rational { n: dpi, d: 1 });
    image.encoder().write_tag(Tag::Software, "PixAlbum")?;
    // The ICC tag is UNDEFINED bytes, as TIFF/EP and Photoshop write it.
    let entry = image.encoder().write_entry_bytes(Type::UNDEFINED, icc)?;
    image
        .encoder()
        .extend_from(&[(Tag::IccProfile, entry)].into_iter().collect());
    image.write_data(data)
}

fn png_file<W: Write>(picture: &Picture, icc: &[u8], dpi: u32, out: W) -> Result<(), Error> {
    let mut info = png::Info::with_size(picture.width, picture.height);
    info.color_type = png::ColorType::Rgb;
    info.icc_profile = Some(Cow::Borrowed(icc));
    let per_metre = (f64::from(dpi) / 0.0254).round() as u32;
    info.pixel_dims = Some(png::PixelDimensions {
        xppu: per_metre,
        yppu: per_metre,
        unit: png::Unit::Meter,
    });
    // PNG stores 16-bit samples big-endian.
    let data: Cow<[u8]> = match &picture.pixels {
        Buffer::U8(v) => {
            info.bit_depth = png::BitDepth::Eight;
            Cow::Borrowed(v)
        }
        Buffer::U16(v) => {
            info.bit_depth = png::BitDepth::Sixteen;
            Cow::Owned(v.iter().flat_map(|s| s.to_be_bytes()).collect())
        }
    };
    let fail = |e: png::EncodingError| Error::Encode(e.to_string());
    let mut encoder = png::Encoder::with_info(out, info).map_err(fail)?;
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header().map_err(fail)?;
    writer.write_image_data(&data).map_err(fail)?;
    writer.finish().map_err(fail)
}

#[cfg(test)]
#[path = "encode_tests.rs"]
mod tests;
