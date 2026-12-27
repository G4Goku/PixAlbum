use super::*;
use crate::encode::{Format, Picture, encode};
use crate::printer::printer_icc;
use crate::profiles::RgbSpace;
use crate::source::Buffer;

#[path = "../tests/support/pdfx.rs"]
mod pdfx;

fn jpeg(dir: &Path, name: &str, width: u32, height: u32) -> PdfPage {
    let pixels: Vec<u8> = (0..width * height)
        .flat_map(|i| [(i % 251) as u8, 128, 40])
        .collect();
    let picture = Picture {
        width,
        height,
        pixels: Buffer::U8(pixels),
    };
    let path = dir.join(name);
    let file = std::io::Cursor::new(Vec::new());
    let mut file = file;
    encode(&picture, Format::Jpeg { quality: 90 }, &[], 300, &mut file).unwrap();
    std::fs::write(&path, file.into_inner()).unwrap();
    PdfPage {
        jpeg: path,
        width,
        height,
        bleed: Bleed::All,
    }
}

fn meta<'a>(icc: &'a [u8]) -> PdfMeta<'a> {
    PdfMeta {
        title: "Asha & Rahul <wedding>",
        app: "PixAlbum test",
        // 48 px pages stand 115 pt tall: room for 3 mm of bleed.
        dpi: 30,
        bleed_mm: 3.0,
        intent_icc: icc,
        condition: "sRGB IEC61966-2.1",
        at_ms: 1_798_115_460_000.0,
        id: [7; 16],
    }
}

#[test]
fn boxes_leave_the_bleed_outside_the_trim() {
    let page = |bleed| PdfPage {
        jpeg: PathBuf::new(),
        width: 3000,
        height: 1500,
        bleed,
    };
    let b = (3.0 * PT_PER_MM) as f32;
    let (media, trim) = page_boxes(&page(Bleed::All), 300, 3.0);
    assert_eq!((media.x2, media.y2), (720.0, 360.0), "300 px an inch");
    assert_eq!(
        (trim.x1, trim.y1, trim.x2, trim.y2),
        (b, b, 720.0 - b, 360.0 - b)
    );
    let (_, left) = page_boxes(&page(Bleed::LeftPage), 300, 3.0);
    assert_eq!((left.x1, left.x2), (b, 720.0), "no bleed at the fold");
    let (_, right) = page_boxes(&page(Bleed::RightPage), 300, 3.0);
    assert_eq!((right.x1, right.x2), (0.0, 720.0 - b));
}

#[test]
fn an_assembled_pdf_meets_pdf_x_4() {
    let dir = tempfile::tempdir().unwrap();
    let mut pages = vec![
        jpeg(dir.path(), "a.jpg", 96, 48),
        jpeg(dir.path(), "b.jpg", 50, 48),
        jpeg(dir.path(), "c.jpg", 50, 48),
    ];
    pages[1].bleed = Bleed::LeftPage;
    pages[2].bleed = Bleed::RightPage;
    let icc = printer_icc(&RgbSpace::Srgb.profile()).unwrap();
    let path = dir.path().join("Album.pdf");
    let entry = assemble(&path, &pages, &meta(&icc), &|| false).unwrap();
    assert_eq!(
        (entry.name.as_str(), entry.pages, entry.width, entry.height),
        ("Album.pdf", Some(3), 96, 48)
    );
    assert!(!dir.path().join(".Album.pdf.part").exists());
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(entry.bytes, bytes.len() as u64);
    let read = pdfx::check_pdfx(&bytes);
    assert_eq!(read.len(), 3);
    for (page, sent) in read.iter().zip(&pages) {
        assert_eq!(
            (page.width, page.height),
            (i64::from(sent.width), i64::from(sent.height))
        );
        assert_eq!(
            page.jpeg,
            std::fs::read(&sent.jpeg).unwrap(),
            "the JPEG as written"
        );
    }
    let text = String::from_utf8_lossy(&bytes);
    assert!(
        text.contains("Asha &amp; Rahul &lt;wedding&gt;"),
        "XML escaped"
    );
    assert!(text.contains("<xmp:CreateDate>2026-12-24T12:31:00Z</xmp:CreateDate>"));
    assert!(text.contains("(D:20261224123100Z"), "Info dates in UTC");
}

#[test]
fn a_cancelled_pdf_leaves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let pages = vec![jpeg(dir.path(), "a.jpg", 8, 8)];
    let icc = printer_icc(&RgbSpace::Srgb.profile()).unwrap();
    let path = dir.path().join("Album.pdf");
    let e = assemble(&path, &pages, &meta(&icc), &|| true).unwrap_err();
    assert!(matches!(e, Error::Cancelled));
    assert!(!path.exists() && !dir.path().join(".Album.pdf.part").exists());
}
