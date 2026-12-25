//! Metadata segments for JPEGs PixAlbum makes itself (the sample project's photos, test photos):
//! a minimal EXIF block and an XMP packet, inserted after the start marker. Never used on a
//! user's photo: originals are only read.

use std::io::Cursor;

use exif::experimental::Writer;
use exif::{Field, In, Tag, Value};

const XMP_HEADER: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";

/// Inserts an APPn segment (`marker` 0xE1 for EXIF/XMP, 0xE2 for ICC) right after the JPEG's
/// start marker. Panics if `jpeg` is not a JPEG or the payload is over 64 KB.
pub fn insert_segment(jpeg: &[u8], marker: u8, payload: &[u8]) -> Vec<u8> {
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

/// Adds an EXIF block with the capture time ("YYYY:MM:DD HH:MM:SS"), make and model.
pub fn with_capture(jpeg: &[u8], date: &str, make: &str, model: &str) -> Vec<u8> {
    let ascii = |tag, s: &str| Field {
        tag,
        ifd_num: In::PRIMARY,
        value: Value::Ascii(vec![s.as_bytes().to_vec()]),
    };
    let fields = [
        ascii(Tag::DateTimeOriginal, date),
        ascii(Tag::Make, make),
        ascii(Tag::Model, model),
    ];
    let mut writer = Writer::new();
    for f in &fields {
        writer.push_field(f);
    }
    let mut tiff = Cursor::new(Vec::new());
    writer.write(&mut tiff, false).expect("write EXIF");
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
