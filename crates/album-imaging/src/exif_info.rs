//! The EXIF fields PixAlbum uses: capture time, camera, lens, exposure, orientation, thumbnail.

use std::io::Cursor;

use exif::{DateTime, Exif, In, Reader, Tag, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct ExifInfo {
    /// The camera clock as written (local time, no zone), as milliseconds since 1970 as if UTC.
    pub captured_ms: Option<i64>,
    pub make: Option<String>,
    pub model: Option<String>,
    pub serial: Option<String>,
    pub lens: Option<String>,
    pub iso: Option<u32>,
    /// As people read it: "1/250", "2s".
    pub shutter: Option<String>,
    pub aperture: Option<f64>,
    pub focal: Option<f64>,
    /// EXIF orientation 1–8 (1 = as stored).
    pub orientation: u8,
    /// Image size from IFD0 (TIFF files); JPEG and PNG sizes come from their own headers.
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// The small JPEG most cameras embed (about 160×120): a placeholder until the real thumbnail.
    pub thumbnail: Option<Vec<u8>>,
}

impl Default for ExifInfo {
    /// No metadata: orientation 1 ("as stored").
    fn default() -> Self {
        Self {
            captured_ms: None,
            make: None,
            model: None,
            serial: None,
            lens: None,
            iso: None,
            shutter: None,
            aperture: None,
            focal: None,
            orientation: 1,
            width: None,
            height: None,
            thumbnail: None,
        }
    }
}

/// Reads EXIF from the start of a file. Returns None when there is none or it cannot be parsed;
/// a few damaged fields do not lose the rest.
pub fn read(head: &[u8]) -> Option<ExifInfo> {
    let mut reader = Reader::new();
    reader.continue_on_error(true);
    let exif = match reader.read_from_container(&mut Cursor::new(head)) {
        Ok(exif) => exif,
        Err(err) => err
            .distill_partial_result(|errors| {
                tracing::debug!(count = errors.len(), "some EXIF fields were unreadable");
            })
            .ok()?,
    };
    Some(ExifInfo {
        captured_ms: captured_ms(&exif),
        make: text(&exif, Tag::Make),
        model: text(&exif, Tag::Model),
        serial: text(&exif, Tag::BodySerialNumber),
        lens: text(&exif, Tag::LensModel),
        iso: uint(&exif, Tag::PhotographicSensitivity),
        shutter: rational(&exif, Tag::ExposureTime).and_then(shutter_text),
        aperture: rational(&exif, Tag::FNumber).map(round1),
        focal: rational(&exif, Tag::FocalLength).map(round1),
        orientation: uint(&exif, Tag::Orientation)
            .filter(|o| (1..=8).contains(o))
            .map_or(1, |o| o as u8),
        width: uint(&exif, Tag::ImageWidth),
        height: uint(&exif, Tag::ImageLength),
        thumbnail: thumbnail(&exif),
    })
}

fn field(exif: &Exif, tag: Tag) -> Option<&Value> {
    exif.get_field(tag, In::PRIMARY).map(|f| &f.value)
}

fn text(exif: &Exif, tag: Tag) -> Option<String> {
    let Value::Ascii(parts) = field(exif, tag)? else {
        return None;
    };
    let raw = parts.first()?;
    let s = String::from_utf8_lossy(raw);
    let s = s.trim_matches(|c: char| c == '\0' || c.is_whitespace());
    (!s.is_empty()).then(|| s.to_string())
}

fn uint(exif: &Exif, tag: Tag) -> Option<u32> {
    field(exif, tag)?.get_uint(0)
}

fn rational(exif: &Exif, tag: Tag) -> Option<f64> {
    match field(exif, tag)? {
        Value::Rational(v) => v.first().filter(|r| r.denom != 0).map(|r| r.to_f64()),
        Value::SRational(v) => v.first().filter(|r| r.denom != 0).map(|r| r.to_f64()),
        _ => None,
    }
}

fn round1(x: f64) -> f64 {
    (x * 10.0).round() / 10.0
}

fn shutter_text(seconds: f64) -> Option<String> {
    if !(seconds > 0.0 && seconds.is_finite()) {
        return None;
    }
    Some(if seconds < 0.3 {
        format!("1/{}", (1.0 / seconds).round())
    } else if (seconds - seconds.round()).abs() < 0.05 {
        format!("{}s", seconds.round())
    } else {
        format!("{seconds:.1}s")
    })
}

fn captured_ms(exif: &Exif) -> Option<i64> {
    let tags = [Tag::DateTimeOriginal, Tag::DateTimeDigitized, Tag::DateTime];
    let (tag, raw) = tags.iter().find_map(|&tag| {
        let Some(Value::Ascii(parts)) = field(exif, tag) else {
            return None;
        };
        parts.first().map(|raw| (tag, raw))
    })?;
    let mut dt = DateTime::from_ascii(raw).ok()?;
    if tag == Tag::DateTimeOriginal
        && let Some(Value::Ascii(sub)) = field(exif, Tag::SubSecTimeOriginal)
        && let Some(sub) = sub.first()
    {
        let _ = dt.parse_subsec(sub);
    }
    let millis = dt.nanosecond.map_or(0, |n| n / 1_000_000);
    naive_ms(
        i64::from(dt.year),
        dt.month,
        dt.day,
        dt.hour,
        dt.minute,
        dt.second,
        millis,
    )
}

/// A wall-clock time as milliseconds since 1970, treating it as UTC. None if out of range.
pub fn naive_ms(year: i64, month: u8, day: u8, h: u8, m: u8, s: u8, millis: u32) -> Option<i64> {
    let valid = (1900..=2200).contains(&year)
        && (1..=12).contains(&month)
        && (1..=31).contains(&day)
        && h < 24
        && m < 60
        && s < 61;
    if !valid {
        return None;
    }
    // Days from civil (Howard Hinnant's algorithm).
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (i64::from(month) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let secs = days * 86_400 + i64::from(h) * 3_600 + i64::from(m) * 60 + i64::from(s);
    Some(secs * 1_000 + i64::from(millis))
}

fn thumbnail(exif: &Exif) -> Option<Vec<u8>> {
    let offset = exif
        .get_field(Tag::JPEGInterchangeFormat, In::THUMBNAIL)?
        .value
        .get_uint(0)? as usize;
    let len = exif
        .get_field(Tag::JPEGInterchangeFormatLength, In::THUMBNAIL)?
        .value
        .get_uint(0)? as usize;
    let bytes = exif.buf().get(offset..offset.checked_add(len)?)?;
    bytes.starts_with(&[0xFF, 0xD8]).then(|| bytes.to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::{self, ExifSpec};

    #[test]
    fn reads_camera_exposure_time_and_thumbnail() {
        let jpeg = testkit::jpeg(32, 24, 3);
        let spec = ExifSpec {
            date: Some("2026:12:20 14:03:05"),
            subsec: Some("25"),
            make: Some("NIKON CORPORATION  "),
            model: Some("NIKON Z 6_2"),
            serial: Some("6012345"),
            lens: Some("NIKKOR Z 24-70mm f/2.8 S"),
            iso: Some(800),
            exposure: Some((1, 250)),
            fnumber: Some((28, 10)),
            focal: Some((50, 1)),
            orientation: Some(6),
            thumbnail: true,
        };
        let info = read(&testkit::with_exif(&jpeg, &spec)).unwrap();
        let expected = naive_ms(2026, 12, 20, 14, 3, 5, 250).unwrap();
        assert_eq!(info.captured_ms, Some(expected));
        assert_eq!(info.make.as_deref(), Some("NIKON CORPORATION"));
        assert_eq!(info.serial.as_deref(), Some("6012345"));
        assert_eq!(info.iso, Some(800));
        assert_eq!(info.shutter.as_deref(), Some("1/250"));
        assert_eq!((info.aperture, info.focal), (Some(2.8), Some(50.0)));
        assert_eq!(info.orientation, 6);
        assert!(info.thumbnail.unwrap().starts_with(&[0xFF, 0xD8]));
    }

    #[test]
    fn no_exif_means_none() {
        assert_eq!(read(&testkit::jpeg(8, 8, 4)), None);
    }

    #[test]
    fn civil_time_matches_known_dates() {
        assert_eq!(naive_ms(1970, 1, 1, 0, 0, 0, 0), Some(0));
        assert_eq!(naive_ms(2000, 3, 1, 0, 0, 0, 0), Some(951_868_800_000));
        assert_eq!(naive_ms(2026, 12, 23, 12, 0, 0, 0), Some(1_798_027_200_000));
        assert_eq!(naive_ms(2026, 13, 1, 0, 0, 0, 0), None);
        assert_eq!(naive_ms(0, 1, 1, 0, 0, 0, 0), None);
    }

    #[test]
    fn shutter_reads_naturally() {
        assert_eq!(shutter_text(0.004).as_deref(), Some("1/250"));
        assert_eq!(shutter_text(2.0).as_deref(), Some("2s"));
        assert_eq!(shutter_text(0.5).as_deref(), Some("0.5s"));
        assert_eq!(shutter_text(0.0), None);
    }
}
