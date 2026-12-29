use std::io::Cursor;

use super::*;
use crate::testkit::renamed_font;

pub(crate) fn bundled(file: &str) -> Vec<u8> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/");
    std::fs::read(format!("{dir}{file}")).unwrap()
}

fn info(bytes: &[u8]) -> Result<FontInfo, &'static str> {
    read_font(&mut Cursor::new(bytes))
}

#[test]
fn every_bundled_font_reads_as_the_catalog_has_it() {
    for f in &crate::fonts().families {
        for (key, file) in &f.files {
            let i = info(&bundled(file)).unwrap();
            assert_eq!(
                (i.family.as_str(), i.key),
                (f.family.as_str(), key.as_str())
            );
            assert!(!i.variable, "{file}");
        }
    }
}

#[test]
fn a_style_that_is_none_of_the_four_is_a_family_of_its_own() {
    let lora = bundled("lora/Lora-Regular.ttf");
    let read = |family: &str, style: &str, bits| {
        let i = info(&renamed_font(&lora, family, style, bits)).unwrap();
        (i.family, i.key)
    };
    let plain = (false, false);
    assert_eq!(read("Nila", "Regular", plain), ("Nila".into(), "400"));
    assert_eq!(
        read("Nila", "Bold Italic", (true, true)),
        ("Nila".into(), "700i")
    );
    assert_eq!(
        read("Nila", "Bold", plain),
        ("Nila".into(), "700"),
        "the bits were not set"
    );
    assert_eq!(read("Nila", "Oblique", plain), ("Nila".into(), "400i"));
    assert_eq!(read("Nila", "Light", plain), ("Nila Light".into(), "400"));
    assert_eq!(
        read("Nila", "Light Italic", plain),
        ("Nila Light".into(), "400i")
    );
    assert_eq!(
        read("Nila Light", "Light", plain),
        ("Nila Light".into(), "400")
    );
    assert_eq!(read("നിള", "Regular", plain), ("നിള".into(), "400"));
    assert_eq!(read("  \"Nila\\\n One\" ", "Regular", plain).0, "Nila One");
    assert_eq!(read(&"N".repeat(300), "Regular", plain).0.len(), MAX_FAMILY);
}

#[test]
fn damaged_and_other_files_are_refused_with_a_reason() {
    let lora = bundled("lora/Lora-Regular.ttf");
    for n in [0, 3, 11, 12, 40, 200, 330] {
        assert!(info(&lora[..n]).is_err(), "cut at {n}");
    }
    assert!(
        info(b"\x89PNG\r\n\x1a\n0000000000000000")
            .unwrap_err()
            .contains("not a font")
    );
    assert!(
        info(b"ttcf0000000000000000")
            .unwrap_err()
            .contains("collection")
    );
    assert!(
        info(b"wOF2000000000000000000")
            .unwrap_err()
            .contains("web font")
    );
    assert!(
        info(&renamed_font(&lora, " ", "Regular", (false, false)))
            .unwrap_err()
            .contains("no name")
    );
}

#[test]
fn line_metrics_come_from_hhea_unless_the_font_says_typographic() {
    let lora = bundled("lora/Lora-Regular.ttf");
    let table = |font: &[u8], tag: &[u8; 4]| {
        let r = (0..40)
            .map(|i| 12 + i * 16)
            .find(|&r| &font[r..r + 4] == tag)
            .unwrap();
        u32_at(font, r + 8).unwrap() as usize
    };
    // Renaming clears the bit that asks for the typographic metrics.
    let mut font = renamed_font(&lora, "Nila", "Regular", (false, false));
    let (hhea, os2) = (table(&font, b"hhea"), table(&font, b"OS/2"));
    font[hhea + 4..hhea + 8].copy_from_slice(&[0x03, 0x20, 0xFF, 0x38]); // 800, -200
    let before = font.clone();
    prepare_font(&mut font);
    assert_eq!(font[os2 + 74..os2 + 78], [0x03, 0x20, 0x00, 0xC8]);
    let changed = font.iter().zip(&before).filter(|(a, b)| a != b).count();
    assert!(changed <= 5, "the line and the style bits, nothing else");
    let mut typographic = before.clone();
    typographic[os2 + 63] |= 0x80;
    prepare_font(&mut typographic);
    assert_eq!(typographic[os2 + 74..os2 + 78], before[os2 + 74..os2 + 78]);
    for n in [0, 5, 12, 100, 400, 2000] {
        prepare_font(&mut before.clone()[..n]);
    }
}

#[test]
fn a_style_only_named_is_marked_too() {
    let mut font = renamed_font(
        &bundled("lora/Lora-Regular.ttf"),
        "Nila",
        "Bold Italic",
        (false, false),
    );
    let (head, os2) = (
        table_at(&font, b"head", 46).unwrap(),
        table_at(&font, b"OS/2", 78).unwrap(),
    );
    prepare_font(&mut font);
    assert_eq!(font[head + 45] & 3, 3);
    assert_eq!(font[os2 + 63] & 0b0110_0001, 0b0010_0001);
    assert_eq!(u16_at(&font, os2 + 4), Some(700));
    let once = font.clone();
    prepare_font(&mut font);
    assert_eq!(font, once);
}

#[test]
fn a_font_with_only_symbols_is_refused() {
    let mut font = renamed_font(
        &bundled("lora/Lora-Regular.ttf"),
        "Signs",
        "Regular",
        (false, false),
    );
    let cmap = table_at(&font, b"cmap", 4).unwrap();
    for i in 0..usize::from(u16_at(&font, cmap + 2).unwrap()) {
        put(&mut font, cmap + 4 + i * 8, 3).unwrap();
        put(&mut font, cmap + 6 + i * 8, 0).unwrap();
    }
    assert!(info(&font).unwrap_err().contains("symbol font"));
}

/// Any byte of the header, the table list or the name table may be wrong; reading never panics.
#[test]
fn wrong_bytes_never_panic() {
    let good = renamed_font(
        &bundled("lora/Lora-Regular.ttf"),
        "Nila",
        "Regular",
        (false, false),
    );
    let at = good
        .windows(8)
        .position(|w| w == [0, 0, 0, 4, 0, 54, 0, 3])
        .unwrap();
    let header = 12 + 16 * usize::from(u16_at(&good, 4).unwrap());
    for i in (0..header).chain(at..at + 100) {
        for value in [0, 1, 0x7F, 0xFF] {
            let mut bad = good.clone();
            bad[i] = value;
            let _ = info(&bad);
            prepare_font(&mut bad);
        }
    }
}
