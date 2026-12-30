//! Contact sheets: their sizes stay within what Claude reads, each spread on a sheet is the
//! spread `render_spread` draws, and tags only cover small boxes.

#[path = "support/scenes.rs"]
mod scenes;

use std::collections::HashMap;
use std::path::Path;

use album_doc::builtin_presets;
use album_render::{
    Fonts, Images, MAX_SIDE, SheetLayout, Tags, encode_jpeg, photo_layout, photo_sheet,
    render_spread, rgba_pixels, spread_layout, spread_sheet, ssim::ssim,
};
use skia_safe::{Data, Image};

struct Photos(HashMap<u32, Image>);

impl Images for Photos {
    fn image(&self, photo: u32) -> Option<Image> {
        self.0.get(&photo).cloned()
    }
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn photos() -> Photos {
    let mut map = HashMap::new();
    for id in [1u32, 2] {
        let file = root().join(format!("../../fixtures/render/photo-{id}.png"));
        let bytes = std::fs::read(file).unwrap();
        map.insert(id, Image::from_encoded(Data::new_copy(&bytes)).unwrap());
    }
    Photos(map)
}

fn fonts() -> Fonts {
    Fonts::load(&root().join("../../assets/fonts")).unwrap()
}

fn tag(id: u32) -> String {
    format!("p{id:04}")
}

/// RGBA of `rect` (whole pixels) cut from an image's pixels `width` wide.
fn cut(pixels: &[u8], width: usize, (x, y, w, h): (usize, usize, usize, usize)) -> Vec<u8> {
    let mut out = Vec::with_capacity(w * h * 4);
    for row in y..y + h {
        let start = (row * width + x) * 4;
        out.extend_from_slice(&pixels[start..start + w * 4]);
    }
    out
}

fn check(layout: &SheetLayout, what: &str) {
    let (w, h) = (layout.width as u32, layout.height as u32);
    assert!(w <= MAX_SIDE && h <= MAX_SIDE, "{what}: {w} × {h}");
    assert!(w * h <= 1_150_000, "{what}: {w} × {h} is over 1.15 MP");
    assert!(layout.shown() >= 1, "{what}: nothing fits");
    for (i, a) in layout.cells.iter().enumerate() {
        assert!(a.left >= 0.0 && a.top >= 0.0, "{what}: cell {i} {a:?}");
        assert!(
            a.right <= w as f32 && a.bottom <= h as f32,
            "{what}: cell {i} {a:?}"
        );
        for b in &layout.cells[i + 1..] {
            assert!(!a.intersects(*b), "{what}: cells {a:?} and {b:?} overlap");
        }
    }
}

#[test]
fn sheets_stay_within_what_claude_reads() {
    let mut album = scenes::album();
    for preset in builtin_presets() {
        album.preset = preset.clone();
        for width in [300, 512, 1024, 1568, 4000] {
            for count in [1, 7, 60] {
                let overview = spread_layout(&album, count, width, true);
                check(
                    &overview,
                    &format!("{} overview at {width}, {count} spreads", preset.id),
                );
                let layout = spread_layout(&album, count, width, false);
                check(
                    &layout,
                    &format!("{} at {width}, {count} spreads", preset.id),
                );
                assert!(overview.shown() >= layout.shown(), "{}", preset.id);
                assert!(layout.shown() <= count);
                // Spreads under 220 px tall only where one column is all there is.
                let first = layout.cells[0];
                if first.height() < 220.0 && layout.shown() > 1 {
                    assert!(
                        layout.cells[1].top > first.top,
                        "{} at {width}: short spreads {first:?} share a row",
                        preset.id
                    );
                }
            }
        }
    }
    for width in [300, 1024, 1568] {
        for count in [1, 36, 500] {
            let layout = photo_layout(count, width);
            check(&layout, &format!("photos at {width}, {count}"));
        }
    }
    // A 12 × 12 album at the default width: two spreads a row, eight on a sheet.
    album.preset = builtin_presets()
        .iter()
        .find(|p| p.id == "square-12")
        .unwrap()
        .clone();
    let layout = spread_layout(&album, 30, 1024, false);
    assert_eq!(layout.shown(), 8, "{layout:?}");
    // Two overview sheets hold a 30-spread 12 × 36 album at the default width.
    album.preset = builtin_presets()
        .iter()
        .find(|p| p.id == "sheet-12x36")
        .unwrap()
        .clone();
    let first = spread_layout(&album, 30, 1024, true);
    assert!(first.shown() >= 15, "{first:?}");
    assert!(first.cells[0].height() >= 100.0, "{first:?}");
    assert_eq!(photo_layout(500, 1024).shown(), 36);
    // Few photos are drawn large, for a close look.
    for (count, least) in [(1, 990.0), (2, 540.0), (4, 490.0), (6, 350.0), (12, 260.0)] {
        for width in [1024, 1568] {
            let layout = photo_layout(count, width);
            check(&layout, &format!("a close look at {width}, {count}"));
            assert_eq!(layout.shown(), count);
            let cell = layout.cells[0].width();
            assert!(width != 1024 || cell >= least, "{count}: {cell}");
        }
    }
}

#[test]
fn a_spread_on_a_sheet_is_the_spread_as_rendered() {
    let album = scenes::album();
    let (photos, fonts) = (photos(), fonts());
    let indices: Vec<usize> = (0..album.spreads.len()).collect();
    let layout = spread_layout(&album, indices.len(), 512, false);
    assert!(layout.shown() >= 3, "{layout:?}");
    let sheet = spread_sheet(&album, &indices, &layout, &photos, &fonts, None).unwrap();
    assert_eq!(
        (sheet.width(), sheet.height()),
        (layout.width, layout.height)
    );
    let sheet_px = rgba_pixels(&sheet).unwrap();
    let bleed = (album.preset.bleed_mm as f32 * layout.px_per_mm).round() as usize;
    for (index, cell) in layout.cells.iter().enumerate() {
        let alone = render_spread(&album, index, layout.px_per_mm, &photos, &fonts).unwrap();
        let alone_px = rgba_pixels(&alone).unwrap();
        let (w, h) = (cell.width() as usize - 2, cell.height() as usize - 2);
        let on_sheet = cut(
            &sheet_px,
            sheet.width() as usize,
            (cell.left as usize + 1, cell.top as usize + 1, w, h),
        );
        let rendered = cut(
            &alone_px,
            alone.width() as usize,
            (bleed + 1, bleed + 1, w, h),
        );
        let score = ssim(&on_sheet, &rendered, w, h);
        assert!(score >= 0.98, "spread {}: SSIM {score}", index + 1);
    }
}

#[test]
fn tags_cover_only_small_boxes() {
    let album = scenes::album();
    let (photos, fonts) = (photos(), fonts());
    // The frame spreads (3, 4) hold the test photos.
    let indices = [2, 3];
    let layout = spread_layout(&album, 2, 1024, false);
    let plain = spread_sheet(&album, &indices, &layout, &photos, &fonts, None).unwrap();
    let size = |_: u32| None;
    let tags = Tags {
        photo: &tag,
        size: &size,
    };
    let tagged = spread_sheet(&album, &indices, &layout, &photos, &fonts, Some(&tags)).unwrap();
    let (a, b) = (rgba_pixels(&plain).unwrap(), rgba_pixels(&tagged).unwrap());
    let changed = a.chunks(4).zip(b.chunks(4)).filter(|(x, y)| x != y).count();
    let share = changed as f64 / (a.len() / 4) as f64;
    assert!(changed > 0 && share < 0.03, "{changed} pixels ({share:.3})");

    let layout = photo_layout(3, 1024);
    let sheet = photo_sheet(&[1, 2, 99], &layout, &photos, &fonts, &tag).unwrap();
    assert_eq!(
        (sheet.width(), sheet.height()),
        (layout.width, layout.height)
    );
    let jpeg = encode_jpeg(&sheet, 82).unwrap();
    assert_eq!(&jpeg[..2], &[0xFF, 0xD8], "a JPEG");
    assert!(jpeg.len() < 200_000, "{} bytes", jpeg.len());
}
