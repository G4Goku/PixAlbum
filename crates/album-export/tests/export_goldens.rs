//! Export goldens: parity album spreads rendered, converted, split and encoded as an export
//! writes them, then compared with committed images in `fixtures/render/export/`.
//! `UPDATE_GOLDENS=1 cargo test -p album-export --test export_goldens` rewrites them.

mod support;

use std::io::Cursor;
use std::path::PathBuf;

use album_doc::Album;
use album_export::compose::device;
use album_export::encode::{Format, Picture, encode};
use album_export::output::{Target, pages, render_picture};
use album_export::pdf::{self, Bleed, PdfMeta, PdfPage};
use album_export::printer::printer_icc;
use album_export::profiles::{ColorProfile, Conversion, Intent, Pixels, RgbSpace};
use album_export::source::{Buffer, Depth};
use album_export::spread::{Conversions, spread_layers};
use album_render::Fonts;
use album_render::ssim::ssim;
use support::pdfx::check_pdfx;
use support::{Fixture, album, fixtures, fonts, updating};

const PX_PER_MM: f32 = 4.0;
/// Small bands, so every golden spans several.
const BAND_BYTES: usize = 300_000;

fn golden_dir() -> PathBuf {
    fixtures().join("export")
}

/// Exports spread `index` to `output` (8-bit), as pages when `split`.
fn export(
    album: &Album,
    index: usize,
    output: &ColorProfile,
    split: bool,
    fonts: &Fonts,
) -> Vec<Picture> {
    let target = Target::new(output, Depth::Eight, Intent::Relative).unwrap();
    let d = device(album, PX_PER_MM);
    let layers = spread_layers(
        album,
        index,
        &d,
        &Fixture,
        &target.working,
        Depth::Eight,
        &Conversions::default(),
    )
    .unwrap();
    let picture =
        render_picture(album, index, PX_PER_MM, &layers, fonts, &target, BAND_BYTES).unwrap();
    if split {
        pages(picture, album, PX_PER_MM)
    } else {
        vec![picture]
    }
}

/// Encodes as PNG with the output profile, then decodes it again, as a reader would.
fn round_trip(picture: &Picture, icc: &[u8]) -> image::RgbImage {
    let mut file = Cursor::new(Vec::new());
    encode(picture, Format::Png, icc, 300, &mut file).unwrap();
    let back = image::load_from_memory(file.get_ref()).unwrap().to_rgb8();
    let Buffer::U8(px) = &picture.pixels else {
        panic!("8-bit picture")
    };
    assert_eq!(back.as_raw(), px, "PNG round trip is exact");
    back
}

fn rgba(img: &image::RgbImage) -> Vec<u8> {
    img.pixels().flat_map(|p| [p[0], p[1], p[2], 255]).collect()
}

/// Compares with the golden, or writes it when updating.
fn check(name: &str, img: &image::RgbImage) {
    let path = golden_dir().join(name);
    if updating() {
        std::fs::create_dir_all(golden_dir()).unwrap();
        img.save(&path).unwrap();
        return;
    }
    let golden = image::open(&path)
        .unwrap_or_else(|e| panic!("{name}: {e}; run with UPDATE_GOLDENS=1"))
        .to_rgb8();
    assert_eq!(golden.dimensions(), img.dimensions(), "{name}: size");
    let s = ssim(
        &rgba(&golden),
        &rgba(img),
        img.width() as usize,
        img.height() as usize,
    );
    assert!(s >= 0.999, "{name}: SSIM {s:.5}");
}

#[test]
fn srgb_exports_match_their_goldens() {
    let (album, fonts) = (album(), fonts());
    let srgb = RgbSpace::Srgb.profile();
    // Spread 3 as pages (frames and crops), 4 (rotated frames), 9 (photo background), 10 (text).
    let pages3 = export(&album, 2, &srgb, true, &fonts);
    assert_eq!(pages3.len(), 2);
    let fold = ((80.0 + 3.0) * PX_PER_MM).round() as u32;
    assert_eq!(
        (pages3[0].width, pages3[1].width),
        (fold, fold),
        "no bleed at the fold"
    );
    for (i, p) in pages3.iter().enumerate() {
        check(
            &format!("export-03-page-{}.png", i + 1),
            &round_trip(p, srgb.icc()),
        );
    }
    for (index, name) in [
        (3, "export-04-rotated.png"),
        (8, "export-09-photo-background.png"),
        (9, "export-10-text.png"),
    ] {
        let spread = export(&album, index, &srgb, false, &fonts);
        check(name, &round_trip(&spread[0], srgb.icc()));
    }
}

#[test]
fn the_cover_exports_at_its_sheet_size_like_its_golden() {
    let (album, fonts) = (album(), fonts());
    let view = album.cover_view().unwrap();
    let srgb = RgbSpace::Srgb.profile();
    let cover = export(&view, 0, &srgb, false, &fonts);
    let sheet = view.preset.spread_with_bleed();
    assert_eq!(
        cover[0].width,
        (sheet.w * f64::from(PX_PER_MM)).round() as u32
    );
    check("export-cover.png", &round_trip(&cover[0], srgb.icc()));
}

#[test]
fn an_adobe_rgb_export_matches_its_golden() {
    let (album, fonts) = (album(), fonts());
    let adobe = RgbSpace::AdobeRgb.profile();
    let spread = export(&album, 3, &adobe, false, &fonts);
    check(
        "export-04-adobe-rgb.png",
        &round_trip(&spread[0], adobe.icc()),
    );
}

#[test]
fn a_lab_profile_export_is_the_adobe_rgb_composite_converted_once() {
    // An sRGB profile that is not ours stands in for a lab's: the spread is composited in
    // Adobe RGB, read out in half floats and converted once to it.
    let lab = ColorProfile::from_icc(lcms2::Profile::new_srgb().icc().unwrap()).unwrap();
    assert!(lab.builtin().is_none());
    let (album, fonts) = (album(), fonts());
    let via_lab = round_trip(&export(&album, 3, &lab, false, &fonts)[0], lab.icc());
    // The same composite as an 8-bit Adobe RGB file, converted afterwards.
    let adobe = export(&album, 3, &RgbSpace::AdobeRgb.profile(), false, &fonts);
    let Buffer::U8(px) = &adobe[0].pixels else {
        panic!("8-bit picture")
    };
    let mut after = vec![0; px.len()];
    Conversion::new(
        &RgbSpace::AdobeRgb.profile(),
        Pixels::Rgb8,
        &lab,
        Pixels::Rgb8,
        Intent::Relative,
    )
    .unwrap()
    .apply(px, &mut after);
    let diffs: Vec<u8> = via_lab
        .as_raw()
        .iter()
        .zip(&after)
        .map(|(a, b)| a.abs_diff(*b))
        .collect();
    let max = diffs.iter().copied().max().unwrap();
    let mean = diffs.iter().map(|&d| f64::from(d)).sum::<f64>() / diffs.len() as f64;
    println!("max {max}, mean {mean:.3}");
    assert!(max <= 3 && mean < 0.2, "max {max}, mean {mean:.3}");
}

#[test]
fn adjusted_photos_export_alike_in_srgb_and_adobe_rgb() {
    // Spread 15: each adjustment alone, then all on a turned frame (cubic resampler).
    alike_in_srgb_and_adobe_rgb(14, "export-15-adjust.png");
}

#[test]
fn looks_export_alike_in_srgb_and_adobe_rgb() {
    // Spread 16: each built-in look, then one at half strength in black and white.
    alike_in_srgb_and_adobe_rgb(15, "export-16-looks.png");
}

#[test]
fn masks_and_blends_export_alike_in_srgb_and_adobe_rgb() {
    // Spread 17: oval, circle and arch frames, fades, and blend modes on photos, shapes, text.
    alike_in_srgb_and_adobe_rgb(16, "export-17-masks-blends.png");
}

#[test]
fn brush_edges_export_alike_in_srgb_and_adobe_rgb() {
    // Spread 18: dry-brush edges on every mask shape, one with a fade, one with a border and a
    // shadow that are not drawn.
    alike_in_srgb_and_adobe_rgb(17, "export-18-brush-edges.png");
}

#[test]
fn ornaments_export_alike_in_srgb_and_adobe_rgb() {
    // Spread 19: every ornament, the three foils and flat colours, foil on plain shapes.
    alike_in_srgb_and_adobe_rgb(18, "export-19-ornaments.png");
}

fn alike_in_srgb_and_adobe_rgb(spread: usize, golden: &str) {
    let (album, fonts) = (album(), fonts());
    let srgb = RgbSpace::Srgb.profile();
    let in_srgb = round_trip(&export(&album, spread, &srgb, false, &fonts)[0], srgb.icc());
    check(golden, &in_srgb);
    // Composited in Adobe RGB, then converted to sRGB: the adjustments' maths runs in sRGB in
    // both, so the pictures agree up to the conversions' rounding.
    let adobe = export(&album, spread, &RgbSpace::AdobeRgb.profile(), false, &fonts);
    let Buffer::U8(px) = &adobe[0].pixels else {
        panic!("8-bit picture")
    };
    let mut back = vec![0; px.len()];
    Conversion::new(
        &RgbSpace::AdobeRgb.profile(),
        Pixels::Rgb8,
        &srgb,
        Pixels::Rgb8,
        Intent::Relative,
    )
    .unwrap()
    .apply(px, &mut back);
    let back = image::RgbImage::from_raw(in_srgb.width(), in_srgb.height(), back).unwrap();
    let s = ssim(
        &rgba(&in_srgb),
        &rgba(&back),
        in_srgb.width() as usize,
        in_srgb.height() as usize,
    );
    println!("{golden}: sRGB against Adobe RGB converted: SSIM {s:.5}");
    assert!(s >= 0.99, "SSIM {s:.5}");
}

/// A PDF page as an export writes it: the picture as a JPEG part (no profile) in a PDF/X-4
/// file, then read back out of the PDF and decoded.
fn through_pdf(pictures: &[Picture], bleeds: &[Bleed], bleed_mm: f64) -> Vec<image::RgbImage> {
    let dir = tempfile::tempdir().unwrap();
    let pages: Vec<PdfPage> = pictures
        .iter()
        .zip(bleeds)
        .enumerate()
        .map(|(n, (p, &bleed))| {
            let jpeg = dir.path().join(format!("{n}.jpg"));
            let mut file = Cursor::new(Vec::new());
            encode(p, Format::Jpeg { quality: 100 }, &[], 102, &mut file).unwrap();
            std::fs::write(&jpeg, file.into_inner()).unwrap();
            PdfPage {
                jpeg,
                width: p.width,
                height: p.height,
                bleed,
            }
        })
        .collect();
    let icc = printer_icc(&RgbSpace::Srgb.profile()).unwrap();
    let meta = PdfMeta {
        title: "Parity",
        app: "PixAlbum test",
        dpi: 102,
        bleed_mm,
        intent_icc: &icc,
        condition: "sRGB IEC61966-2.1",
        at_ms: 0.0,
        id: [1; 16],
    };
    let path = dir.path().join("Parity.pdf");
    pdf::assemble(&path, &pages, &meta, &|| false).unwrap();
    check_pdfx(&std::fs::read(&path).unwrap())
        .into_iter()
        .map(|page| image::load_from_memory(&page.jpeg).unwrap().to_rgb8())
        .collect()
}

/// A JPEG page against a lossless golden: close, not equal.
fn check_jpeg(name: &str, img: &image::RgbImage) {
    if updating() {
        return; // The goldens are the image exports' own.
    }
    let golden = image::open(golden_dir().join(name)).unwrap().to_rgb8();
    assert_eq!(golden.dimensions(), img.dimensions(), "{name}: size");
    let s = ssim(
        &rgba(&golden),
        &rgba(img),
        img.width() as usize,
        img.height() as usize,
    );
    println!("{name} through PDF: SSIM {s:.5}");
    assert!(s >= 0.99, "{name} through PDF: SSIM {s:.5}");
}

#[test]
fn pdf_pages_match_the_image_goldens() {
    let (album, fonts) = (album(), fonts());
    let srgb = RgbSpace::Srgb.profile();
    let pages3 = export(&album, 2, &srgb, true, &fonts);
    let read = through_pdf(
        &pages3,
        &[Bleed::LeftPage, Bleed::RightPage],
        album.preset.bleed_mm,
    );
    for (i, img) in read.iter().enumerate() {
        check_jpeg(&format!("export-03-page-{}.png", i + 1), img);
    }
    let spread = export(&album, 9, &srgb, false, &fonts);
    let read = through_pdf(&spread, &[Bleed::All], album.preset.bleed_mm);
    check_jpeg("export-10-text.png", &read[0]);
    let view = album.cover_view().unwrap();
    let cover = export(&view, 0, &srgb, false, &fonts);
    let read = through_pdf(&cover, &[Bleed::All], view.preset.bleed_mm);
    check_jpeg("export-cover.png", &read[0]);
}
