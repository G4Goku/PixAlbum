//! JPEG structure without decoding: the frame size and the embedded XMP packet.

use std::io::{Read, Seek, SeekFrom};

const XMP_HEADER: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";

/// Width and height from the frame header (SOF). Walks segment headers with seeks, so it reads a
/// few bytes per segment even when a large preview or colour profile comes first.
pub fn dimensions<R: Read + Seek>(r: &mut R) -> Option<(u32, u32)> {
    let mut soi = [0u8; 2];
    r.read_exact(&mut soi).ok()?;
    if soi != [0xFF, 0xD8] {
        return None;
    }
    loop {
        let marker = next_marker(r)?;
        if is_standalone(marker) {
            continue;
        }
        if matches!(marker, 0xD9 | 0xDA) {
            return None; // end of image, or scan data before any frame header
        }
        let mut len = [0u8; 2];
        r.read_exact(&mut len).ok()?;
        let len = i64::from(u16::from_be_bytes(len));
        if len < 2 {
            return None;
        }
        if is_sof(marker) {
            let mut sof = [0u8; 5];
            r.read_exact(&mut sof).ok()?;
            let height = u32::from(u16::from_be_bytes([sof[1], sof[2]]));
            let width = u32::from(u16::from_be_bytes([sof[3], sof[4]]));
            return (width > 0 && height > 0).then_some((width, height));
        }
        r.seek(SeekFrom::Current(len - 2)).ok()?;
    }
}

/// The XMP packet from the first APP1 segment that holds one, if it lies within `head`.
pub fn xmp_packet(head: &[u8]) -> Option<&str> {
    if !head.starts_with(&[0xFF, 0xD8]) {
        return None;
    }
    let mut i = 2;
    while i + 4 <= head.len() {
        if head[i] != 0xFF {
            return None;
        }
        let marker = head[i + 1];
        if marker == 0xFF {
            i += 1;
            continue;
        }
        if is_standalone(marker) {
            i += 2;
            continue;
        }
        if matches!(marker, 0xD9 | 0xDA) {
            return None;
        }
        let len = usize::from(u16::from_be_bytes([head[i + 2], head[i + 3]]));
        let end = i + 2 + len;
        if len < 2 || end > head.len() {
            return None;
        }
        let payload = &head[i + 4..end];
        if marker == 0xE1 && payload.starts_with(XMP_HEADER) {
            let packet = std::str::from_utf8(&payload[XMP_HEADER.len()..]).ok()?;
            return Some(packet.trim_end_matches(['\0', ' ', '\n', '\r']));
        }
        i = end;
    }
    None
}

/// Reads up to the next marker byte, skipping stray bytes and fill bytes (0xFF 0xFF …).
fn next_marker<R: Read>(r: &mut R) -> Option<u8> {
    let mut byte = [0u8; 1];
    loop {
        r.read_exact(&mut byte).ok()?;
        if byte[0] == 0xFF {
            break;
        }
    }
    loop {
        r.read_exact(&mut byte).ok()?;
        if byte[0] != 0xFF {
            return Some(byte[0]);
        }
    }
}

fn is_standalone(marker: u8) -> bool {
    matches!(marker, 0x01 | 0xD0..=0xD8)
}

fn is_sof(marker: u8) -> bool {
    matches!(marker, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;
    use crate::testkit;

    #[test]
    fn reads_the_frame_size_past_other_segments() {
        let jpeg = testkit::jpeg(64, 48, 1);
        let with_xmp = testkit::with_xmp(&jpeg, &testkit::xmp_packet(Some(4), None, &[]));
        assert_eq!(dimensions(&mut Cursor::new(&with_xmp)), Some((64, 48)));
        assert_eq!(dimensions(&mut Cursor::new(&with_xmp[..40])), None);
        assert_eq!(dimensions(&mut Cursor::new(b"not a jpeg")), None);
    }

    #[test]
    fn finds_the_embedded_xmp_packet() {
        let jpeg = testkit::jpeg(16, 16, 2);
        assert_eq!(xmp_packet(&jpeg), None);
        let packet = testkit::xmp_packet(Some(3), Some("Green"), &["Bride"]);
        let with_xmp = testkit::with_xmp(&jpeg, &packet);
        let found = xmp_packet(&with_xmp).unwrap();
        assert!(found.contains("xmp:Rating=\"3\""));
    }
}
