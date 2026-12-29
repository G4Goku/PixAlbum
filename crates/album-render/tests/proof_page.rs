//! Client proof pages: a spread cut to its trim with the proof marks, against a golden
//! (`fixtures/render/proof/page.png`; refresh with `UPDATE_GOLDENS=1 cargo test -p album-render
//! --test proof_page` and look at it before committing). The studio's name only touches the
//! bottom-right corner, and without fonts no page is made.

#[path = "support/scenes.rs"]
mod scenes;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use album_render::{
    Fonts, Images, encode_png, render_proof_page, render_spread, render_trimmed, rgba_pixels,
    ssim::ssim,
};
use skia_safe::{Data, Image};

const WIDTH: u32 = 800;
const SPREAD: usize = 2;
const STUDIO: &str = "Studio Lumen";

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

fn golden() -> PathBuf {
    root().join("../../fixtures/render/proof/page.png")
}

#[test]
fn a_proof_page_matches_its_golden() {
    let album = scenes::album();
    let page = render_proof_page(&album, SPREAD, WIDTH, &photos(), &fonts(), Some(STUDIO)).unwrap();
    let trim = album.preset.spread();
    let height = (trim.h * f64::from(WIDTH) / trim.w).round() as i32;
    assert_eq!(page.dimensions(), (WIDTH as i32, height).into());
    let path = golden();
    if std::env::var_os("UPDATE_GOLDENS").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, encode_png(&page).unwrap()).unwrap();
    }
    let want = Image::from_encoded(Data::new_copy(&std::fs::read(&path).unwrap())).unwrap();
    assert_eq!(want.dimensions(), page.dimensions());
    let (w, h) = (page.width() as usize, page.height() as usize);
    let score = ssim(
        &rgba_pixels(&page).unwrap(),
        &rgba_pixels(&want).unwrap(),
        w,
        h,
    );
    assert!(score >= 0.995, "SSIM {score:.5}");
}

#[test]
fn the_page_is_the_trimmed_spread_under_the_marks() {
    let album = scenes::album();
    let photos = photos();
    let fonts = fonts();
    let page = render_proof_page(&album, SPREAD, WIDTH, &photos, &fonts, None).unwrap();
    let ppm = WIDTH as f32 / album.preset.spread().w as f32;
    let full = render_spread(&album, SPREAD, ppm, &photos, &fonts).unwrap();
    let bleed = (album.preset.bleed_mm as f32 * ppm).round() as usize;
    let (pw, ph) = (page.width() as usize, page.height() as usize);
    let fw = full.width() as usize;
    let (a, b) = (rgba_pixels(&page).unwrap(), rgba_pixels(&full).unwrap());
    // The top-left corner is clear of the diagonal word: there the page is the spread.
    let mut worst = 0u8;
    for y in 0..ph / 12 {
        for x in 0..pw / 12 {
            for c in 0..3 {
                let p = a[(y * pw + x) * 4 + c];
                let q = b[((y + bleed) * fw + x + bleed) * 4 + c];
                worst = worst.max(p.abs_diff(q));
            }
        }
    }
    assert!(worst <= 2, "the corner differs by {worst}");
    // The band through the middle carries the word.
    let y = ph / 2;
    let differs = (0..pw)
        .filter(|&x| {
            let p = (y * pw + x) * 4;
            let q = ((y + bleed) * fw + x + bleed) * 4;
            (0..3).any(|c| a[p + c].abs_diff(b[q + c]) > 8)
        })
        .count();
    assert!(
        differs > pw / 20,
        "only {differs} px of the middle row are marked"
    );
}

#[test]
fn the_studio_name_only_changes_the_corner() {
    let album = scenes::album();
    let (photos, fonts) = (photos(), fonts());
    let plain = render_proof_page(&album, SPREAD, WIDTH, &photos, &fonts, None).unwrap();
    let named = render_proof_page(&album, SPREAD, WIDTH, &photos, &fonts, Some(STUDIO)).unwrap();
    let (w, h) = (plain.width() as usize, plain.height() as usize);
    let (a, b) = (rgba_pixels(&plain).unwrap(), rgba_pixels(&named).unwrap());
    let mut changed = 0;
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            if a[i..i + 3] != b[i..i + 3] {
                changed += 1;
                assert!(x > w / 2 && y > h * 8 / 10, "({x}, {y}) changed");
            }
        }
    }
    assert!(changed > 100, "the name drew {changed} pixels");
}

#[test]
fn no_page_is_made_without_fonts() {
    let album = scenes::album();
    assert!(render_proof_page(&album, SPREAD, WIDTH, &photos(), &Fonts::none(), None).is_err());
}

#[test]
fn the_trimmed_spread_has_no_marks() {
    let album = scenes::album();
    let photos = photos();
    let fonts = fonts();
    let plain = render_trimmed(&album, SPREAD, WIDTH, &photos, &fonts).unwrap();
    let page = render_proof_page(&album, SPREAD, WIDTH, &photos, &fonts, None).unwrap();
    assert_eq!(
        (plain.width(), plain.height()),
        (page.width(), page.height())
    );
    let ppm = WIDTH as f32 / album.preset.spread().w as f32;
    let full = render_spread(&album, SPREAD, ppm, &photos, &fonts).unwrap();
    let bleed = (album.preset.bleed_mm as f32 * ppm).round() as usize;
    let (pw, ph) = (plain.width() as usize, plain.height() as usize);
    let fw = full.width() as usize;
    let (a, b) = (rgba_pixels(&plain).unwrap(), rgba_pixels(&full).unwrap());
    let mut worst = 0u8;
    for y in 0..ph {
        for x in 0..pw {
            for c in 0..3 {
                let p = a[(y * pw + x) * 4 + c];
                let q = b[((y + bleed) * fw + x + bleed) * 4 + c];
                worst = worst.max(p.abs_diff(q));
            }
        }
    }
    assert!(worst <= 2, "the trimmed spread differs by {worst}");
}
