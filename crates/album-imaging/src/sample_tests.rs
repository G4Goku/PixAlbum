use super::*;
use crate::{exif_info, jpeg, naive_ms, xmp};

#[test]
fn metadata_spans_one_day_in_four_chapters() {
    let metas: Vec<SampleMeta> = (0..SAMPLE_COUNT).map(sample_meta).collect();
    let names: std::collections::HashSet<_> = metas.iter().map(|m| &m.name).collect();
    assert_eq!(names.len(), SAMPLE_COUNT);
    assert_eq!(metas[0].name, "EVT_001.jpg");

    // Times rise, and the chapters are an hour or more apart.
    let minutes: Vec<u32> = metas
        .iter()
        .map(|m| {
            let t = &m.captured[11..];
            t[..2].parse::<u32>().unwrap() * 60 + t[3..5].parse::<u32>().unwrap()
        })
        .collect();
    assert!(minutes.windows(2).all(|w| w[0] <= w[1]), "{minutes:?}");
    let gaps = minutes.windows(2).filter(|w| w[1] - w[0] >= 60).count();
    assert_eq!(gaps, 3, "{minutes:?}");
    assert!(metas.iter().all(|m| m.captured.starts_with("2026:06:14 ")));

    let portraits = metas.iter().filter(|m| m.height > m.width).count();
    assert_eq!(portraits, SAMPLE_COUNT / 5);
    let count = |k: &str| metas.iter().filter(|m| m.keywords.contains(&k)).count();
    assert!(count("family") >= 12 && count("couple") >= 18 && count("decor") >= 5);
    let rated = metas.iter().filter(|m| m.rating.is_some()).count();
    assert!((10..=16).contains(&rated), "{rated}");
    assert!(metas.iter().any(|m| m.label == Some("Green")));
}

#[test]
fn a_photo_carries_its_pixels_and_metadata() {
    for i in [0, 4, 37] {
        let meta = sample_meta(i);
        let photo = sample_photo(i);
        assert_eq!(photo.name, meta.name);

        let decoded = image::load_from_memory(&photo.jpeg).unwrap();
        assert_eq!(
            (decoded.width(), decoded.height()),
            (meta.width, meta.height)
        );
        let size = jpeg::dimensions(&mut std::io::Cursor::new(&photo.jpeg));
        assert_eq!(size, Some((meta.width, meta.height)));

        let exif = exif_info::read(&photo.jpeg).expect("EXIF");
        let (h, m, s) = (
            meta.captured[11..13].parse().unwrap(),
            meta.captured[14..16].parse().unwrap(),
            meta.captured[17..19].parse().unwrap(),
        );
        assert_eq!(exif.captured_ms, naive_ms(2026, 6, 14, h, m, s, 0));
        assert_eq!(exif.model.as_deref(), Some(SAMPLE_CAMERA.1));

        let info = xmp::parse(jpeg::xmp_packet(&photo.jpeg).expect("XMP"));
        assert_eq!(info.rating, meta.rating);
        assert_eq!(info.keywords, meta.keywords);
        assert_eq!(info.label.is_some(), meta.label.is_some());
    }
}

#[test]
fn the_same_index_gives_the_same_photo() {
    let a = sample_photo(9);
    assert_eq!(a.jpeg, sample_photo(9).jpeg);
    assert_ne!(a.jpeg, sample_photo(10).jpeg);
    // Real JPEGs of a sensible size, not flat colour.
    assert!(
        a.jpeg.len() > 150_000 && a.jpeg.len() < 3_000_000,
        "{}",
        a.jpeg.len()
    );
}
