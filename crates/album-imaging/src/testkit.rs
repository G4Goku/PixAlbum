//! Builders for test photos: small JPEGs with EXIF and XMP, made at test time so no photos are
//! checked in. Compiled for this crate's tests and, with the `testkit` feature, for others'.

use std::io::Cursor;

use exif::experimental::Writer;
use exif::{Field, In, Rational, Tag, Value};
use image::ExtendedColorType;
use image::codecs::jpeg::JpegEncoder;

const XMP_HEADER: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";

/// A gradient JPEG; different seeds give different bytes (and fingerprints).
pub fn jpeg(width: u32, height: u32, seed: u8) -> Vec<u8> {
    let mut rgb = Vec::with_capacity((width * height * 3) as usize);
    for y in 0..height {
        for x in 0..width {
            rgb.push(((x * 255) / width.max(1)) as u8 ^ seed);
            rgb.push(((y * 255) / height.max(1)) as u8);
            rgb.push(seed.wrapping_mul(37));
        }
    }
    jpeg_from_rgb(width, height, &rgb)
}

/// A JPEG of exactly these RGB pixels (high quality, so tests can check colours).
pub fn jpeg_from_rgb(width: u32, height: u32, rgb: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, 95)
        .encode(rgb, width, height, ExtendedColorType::Rgb8)
        .expect("encode a test JPEG");
    out
}

/// Embeds an ICC profile as one APP2 `ICC_PROFILE` segment.
pub fn with_icc(jpeg: &[u8], icc: &[u8]) -> Vec<u8> {
    let mut payload = b"ICC_PROFILE\0\x01\x01".to_vec();
    payload.extend_from_slice(icc);
    insert_segment(jpeg, 0xE2, &payload)
}

#[derive(Debug, Default, Clone)]
pub struct ExifSpec {
    /// "YYYY:MM:DD HH:MM:SS"
    pub date: Option<&'static str>,
    pub subsec: Option<&'static str>,
    pub make: Option<&'static str>,
    pub model: Option<&'static str>,
    pub serial: Option<&'static str>,
    pub lens: Option<&'static str>,
    pub iso: Option<u16>,
    pub exposure: Option<(u32, u32)>,
    pub fnumber: Option<(u32, u32)>,
    pub focal: Option<(u32, u32)>,
    pub orientation: Option<u16>,
    pub thumbnail: bool,
}

/// Inserts an EXIF APP1 segment right after the JPEG's start marker.
pub fn with_exif(jpeg: &[u8], spec: &ExifSpec) -> Vec<u8> {
    let ascii = |tag, s: &str| Field {
        tag,
        ifd_num: In::PRIMARY,
        value: Value::Ascii(vec![s.as_bytes().to_vec()]),
    };
    let short = |tag, v: u16| Field {
        tag,
        ifd_num: In::PRIMARY,
        value: Value::Short(vec![v]),
    };
    let rational = |tag, (num, denom): (u32, u32)| Field {
        tag,
        ifd_num: In::PRIMARY,
        value: Value::Rational(vec![Rational { num, denom }]),
    };

    let mut fields = Vec::new();
    let texts = [
        (Tag::DateTimeOriginal, spec.date),
        (Tag::SubSecTimeOriginal, spec.subsec),
        (Tag::Make, spec.make),
        (Tag::Model, spec.model),
        (Tag::BodySerialNumber, spec.serial),
        (Tag::LensModel, spec.lens),
    ];
    fields.extend(texts.iter().filter_map(|(t, v)| v.map(|v| ascii(*t, v))));
    fields.extend(spec.iso.map(|v| short(Tag::PhotographicSensitivity, v)));
    fields.extend(spec.orientation.map(|v| short(Tag::Orientation, v)));
    fields.extend(spec.exposure.map(|v| rational(Tag::ExposureTime, v)));
    fields.extend(spec.fnumber.map(|v| rational(Tag::FNumber, v)));
    fields.extend(spec.focal.map(|v| rational(Tag::FocalLength, v)));
    if fields.is_empty() {
        fields.push(ascii(Tag::Software, "PixAlbum tests"));
    }
    let thumb = spec.thumbnail.then(|| self::jpeg(16, 12, 9));

    let mut writer = Writer::new();
    for f in &fields {
        writer.push_field(f);
    }
    if let Some(t) = &thumb {
        writer.set_jpeg(t, In::THUMBNAIL);
    }
    let mut tiff = Cursor::new(Vec::new());
    writer.write(&mut tiff, false).expect("write test EXIF");

    let mut payload = b"Exif\0\0".to_vec();
    payload.extend(tiff.into_inner());
    insert_segment(jpeg, 0xE1, &payload)
}

/// Inserts an XMP APP1 segment right after the JPEG's start marker.
pub fn with_xmp(jpeg: &[u8], packet: &str) -> Vec<u8> {
    let mut payload = XMP_HEADER.to_vec();
    payload.extend_from_slice(packet.as_bytes());
    insert_segment(jpeg, 0xE1, &payload)
}

/// A minimal XMP packet as Lightroom writes it (properties as attributes, keywords in dc:subject).
pub fn xmp_packet(rating: Option<i8>, label: Option<&str>, keywords: &[&str]) -> String {
    let mut attrs = String::new();
    if let Some(r) = rating {
        attrs.push_str(&format!(" xmp:Rating=\"{r}\""));
    }
    if let Some(l) = label {
        attrs.push_str(&format!(" xmp:Label=\"{l}\""));
    }
    let subject = if keywords.is_empty() {
        String::new()
    } else {
        let items: String = keywords
            .iter()
            .map(|k| format!("<rdf:li>{}</rdf:li>", quick_xml::escape::escape(*k)))
            .collect();
        format!("<dc:subject><rdf:Bag>{items}</rdf:Bag></dc:subject>")
    };
    format!(
        r#"<?xpacket begin="" id="W5M0MpCehiHzreSzNTczkc9d"?><x:xmpmeta xmlns:x="adobe:ns:meta/"><rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"><rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmlns:dc="http://purl.org/dc/elements/1.1/"{attrs}>{subject}</rdf:Description></rdf:RDF></x:xmpmeta><?xpacket end="w"?>"#
    )
}

fn insert_segment(jpeg: &[u8], marker: u8, payload: &[u8]) -> Vec<u8> {
    assert!(jpeg.starts_with(&[0xFF, 0xD8]), "not a JPEG");
    let len = u16::try_from(payload.len() + 2).expect("segment payload too large");
    let mut out = Vec::with_capacity(jpeg.len() + payload.len() + 4);
    out.extend_from_slice(&jpeg[..2]);
    out.extend_from_slice(&[0xFF, marker]);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(payload);
    out.extend_from_slice(&jpeg[2..]);
    out
}
