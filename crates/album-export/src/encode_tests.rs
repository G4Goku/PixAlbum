use std::io::Cursor;

use image::{DynamicImage, ImageDecoder};

use super::*;
use crate::profiles::RgbSpace;

fn picture(sixteen: bool) -> Picture {
    let (w, h) = (40u32, 24u32);
    let mut v = Vec::new();
    for y in 0..h {
        for x in 0..w {
            v.extend([x * 6, y * 10, (x + y) * 4]);
        }
    }
    let pixels = if sixteen {
        Buffer::U16(v.iter().map(|&c| (c * 257 + 3) as u16).collect())
    } else {
        Buffer::U8(v.iter().map(|&c| c as u8).collect())
    };
    Picture {
        width: w,
        height: h,
        pixels,
    }
}

fn write(p: &Picture, format: Format, icc: &[u8], dpi: u32) -> Vec<u8> {
    let mut out = Cursor::new(Vec::new());
    encode(p, format, icc, dpi, &mut out).unwrap();
    out.into_inner()
}

fn decoded(bytes: &[u8]) -> (DynamicImage, Option<Vec<u8>>) {
    let mut decoder = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .unwrap()
        .into_decoder()
        .unwrap();
    let icc = decoder.icc_profile().unwrap();
    (DynamicImage::from_decoder(decoder).unwrap(), icc)
}

/// Units and densities of the JFIF header.
fn jfif_density(bytes: &[u8]) -> (u8, u16, u16) {
    let i = bytes.windows(5).position(|w| w == b"JFIF\0").unwrap();
    let be = |k: usize| u16::from_be_bytes([bytes[k], bytes[k + 1]]);
    (bytes[i + 7], be(i + 8), be(i + 10))
}

/// Sampling factors of the three components in the JPEG frame header.
fn jpeg_sampling(bytes: &[u8]) -> Vec<u8> {
    let i = bytes
        .windows(2)
        .position(|w| w == [0xFF, 0xC0] || w == [0xFF, 0xC1])
        .expect("a baseline frame");
    let comps = bytes[i + 9] as usize;
    (0..comps).map(|c| bytes[i + 11 + c * 3]).collect()
}

#[test]
fn jpeg_is_444_with_profile_and_dpi() {
    let icc = RgbSpace::AdobeRgb.icc();
    let p = picture(false);
    let bytes = write(&p, Format::Jpeg { quality: 100 }, icc, 300);
    assert_eq!(
        jpeg_sampling(&bytes),
        [0x11, 0x11, 0x11],
        "no chroma subsampling"
    );
    assert_eq!(jfif_density(&bytes), (1, 300, 300), "dots per inch");
    let (img, read_icc) = decoded(&bytes);
    assert_eq!(read_icc.as_deref(), Some(icc));
    let Buffer::U8(want) = &p.pixels else {
        unreachable!()
    };
    let worst = img
        .to_rgb8()
        .as_raw()
        .iter()
        .zip(want)
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap();
    assert!(worst <= 3, "quality 100 is off by {worst}");
    assert!(
        encode(
            &picture(true),
            Format::Jpeg { quality: 90 },
            icc,
            300,
            Cursor::new(Vec::new())
        )
        .is_err(),
        "8 bits only"
    );
}

#[test]
fn tiff_keeps_every_bit_with_profile_and_dpi() {
    let icc = RgbSpace::DisplayP3.icc();
    for compression in [
        TiffCompression::None,
        TiffCompression::Lzw,
        TiffCompression::Deflate,
    ] {
        for sixteen in [false, true] {
            let p = picture(sixteen);
            let bytes = write(&p, Format::Tiff { compression }, icc, 254);
            let mut d = tiff::decoder::Decoder::new(Cursor::new(&bytes)).unwrap();
            let read_icc = d.get_tag(Tag::IccProfile).unwrap().into_u8_vec().unwrap();
            assert_eq!(read_icc, icc);
            assert_eq!(
                d.get_tag(Tag::ResolutionUnit).unwrap().into_u16().unwrap(),
                2,
                "inches"
            );
            let x = d.get_tag(Tag::XResolution).unwrap();
            assert!(
                matches!(x, tiff::decoder::ifd::Value::Rational(254, 1)),
                "{x:?}"
            );
            let (img, _) = decoded(&bytes);
            match &p.pixels {
                Buffer::U8(v) => assert_eq!(img.to_rgb8().as_raw(), v, "{compression:?} 8-bit"),
                Buffer::U16(v) => assert_eq!(img.to_rgb16().as_raw(), v, "{compression:?} 16-bit"),
            }
        }
    }
}

#[test]
fn png_keeps_every_bit_with_profile_and_dpi() {
    let icc = RgbSpace::Srgb.icc();
    for sixteen in [false, true] {
        let p = picture(sixteen);
        let bytes = write(&p, Format::Png, icc, 300);
        let reader = png::Decoder::new(Cursor::new(&bytes)).read_info().unwrap();
        let info = reader.info();
        assert_eq!(info.icc_profile.as_deref(), Some(icc));
        let dims = info.pixel_dims.unwrap();
        assert_eq!(
            (dims.xppu, dims.unit),
            (11811, png::Unit::Meter),
            "300 dpi in pixels per metre"
        );
        let (img, _) = decoded(&bytes);
        match &p.pixels {
            Buffer::U8(v) => assert_eq!(img.to_rgb8().as_raw(), v),
            Buffer::U16(v) => assert_eq!(img.to_rgb16().as_raw(), v),
        }
    }
}

#[test]
fn a_picture_must_match_its_size() {
    let mut p = picture(false);
    p.width += 1;
    assert!(
        encode(
            &p,
            Format::Png,
            RgbSpace::Srgb.icc(),
            300,
            Cursor::new(Vec::new())
        )
        .is_err()
    );
}
