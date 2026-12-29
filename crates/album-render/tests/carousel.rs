//! Social carousel slides: a spread across two 4:5 slides against goldens
//! (`fixtures/render/carousel/{left,right}.png`; refresh with `UPDATE_GOLDENS=1 cargo test -p
//! album-render --test carousel` and look at them before committing). The slides are the trimmed
//! spread cut at its fold, the bands are plain, the studio's name only touches the bottom band
//! of the right slide, and the cover slide is the front board.

#[path = "support/scenes.rs"]
mod scenes;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use album_render::{
    Fonts, Images, SLIDE, cover_slide, encode_png, render_trimmed, rgba_pixels, spread_slides,
    ssim::ssim,
};
use skia_safe::{Data, Image};

const SPREAD: usize = 2;
const STUDIO: &str = "Studio Lumen";
const WHITE: [u8; 3] = [255, 255, 255];
const CHARCOAL: [u8; 3] = [0x15, 0x14, 0x17];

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

fn golden(name: &str) -> PathBuf {
    root().join(format!("../../fixtures/render/carousel/{name}.png"))
}

fn pixels(image: &Image) -> Vec<u8> {
    rgba_pixels(image).unwrap()
}

/// The RGBA of pixel (x, y) in `px`, a `w`-wide picture.
fn at(px: &[u8], w: usize, x: usize, y: usize) -> [u8; 4] {
    let i = (y * w + x) * 4;
    [px[i], px[i + 1], px[i + 2], px[i + 3]]
}

#[test]
fn the_slides_match_their_goldens() {
    let album = scenes::album();
    // Charcoal bands, so the white spread's edges show, and the studio's name in its light shade.
    let slides =
        spread_slides(&album, SPREAD, &photos(), &fonts(), CHARCOAL, Some(STUDIO)).unwrap();
    for (slide, name) in slides.iter().zip(["left", "right"]) {
        assert_eq!(slide.dimensions(), (SLIDE.0 as i32, SLIDE.1 as i32).into());
        let path = golden(name);
        if std::env::var_os("UPDATE_GOLDENS").is_some() {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, encode_png(slide).unwrap()).unwrap();
        }
        let want = Image::from_encoded(Data::new_copy(&std::fs::read(&path).unwrap())).unwrap();
        let score = ssim(
            &pixels(slide),
            &pixels(&want),
            SLIDE.0 as usize,
            SLIDE.1 as usize,
        );
        assert!(score >= 0.995, "{name}: SSIM {score:.5}");
    }
}

#[test]
fn the_slides_are_the_spread_cut_at_its_fold() {
    let album = scenes::album();
    let [left, right] = spread_slides(&album, SPREAD, &photos(), &fonts(), CHARCOAL, None).unwrap();
    let trim = album.preset.spread();
    let (sw, sh) = (SLIDE.0 as usize * 2, SLIDE.1 as usize);
    let scale = (sw as f64 / trim.w).min(sh as f64 / trim.h);
    let width = ((trim.w * scale / 2.0).floor() * 2.0) as u32;
    let spread = render_trimmed(&album, SPREAD, width, &photos(), &fonts()).unwrap();
    let (pw, ph) = (spread.width() as usize, spread.height() as usize);
    let (x0, y0) = ((sw - pw) / 2, (sh - ph) / 2);
    assert_eq!(x0 + pw / 2, SLIDE.0 as usize, "the fold is on the break");
    let (want, l, r) = (pixels(&spread), pixels(&left), pixels(&right));
    let slide_w = SLIDE.0 as usize;
    for y in (0..ph).step_by(7) {
        for x in (0..pw).step_by(5) {
            let (sx, sy) = (x0 + x, y0 + y);
            let got = if sx < slide_w {
                at(&l, slide_w, sx, sy)
            } else {
                at(&r, slide_w, sx - slide_w, sy)
            };
            let diff = got
                .iter()
                .zip(at(&want, pw, x, y))
                .map(|(a, b)| a.abs_diff(b))
                .max()
                .unwrap();
            assert!(diff <= 2, "({x}, {y}) differs by {diff}");
        }
    }
    // The bands above and below are the band's colour, on both slides.
    for px in [&l, &r] {
        for y in [0, y0.saturating_sub(1), (y0 + ph + 1).min(sh - 1), sh - 1] {
            if y >= y0 && y < y0 + ph {
                continue;
            }
            for x in (0..slide_w).step_by(97) {
                assert_eq!(&at(px, slide_w, x, y)[..3], &CHARCOAL, "band at ({x}, {y})");
            }
        }
    }
}

#[test]
fn the_studio_name_only_touches_the_right_slides_bottom_band() {
    let album = scenes::album();
    let plain = spread_slides(&album, SPREAD, &photos(), &fonts(), WHITE, None).unwrap();
    let named = spread_slides(&album, SPREAD, &photos(), &fonts(), WHITE, Some(STUDIO)).unwrap();
    assert_eq!(
        pixels(&plain[0]),
        pixels(&named[0]),
        "the left slide is untouched"
    );
    let (a, b) = (pixels(&plain[1]), pixels(&named[1]));
    let w = SLIDE.0 as usize;
    let changed: Vec<usize> = (0..SLIDE.1 as usize)
        .filter(|&y| (0..w).any(|x| at(&a, w, x, y) != at(&b, w, x, y)))
        .collect();
    assert!(!changed.is_empty(), "the name is drawn");
    let trim = album.preset.spread();
    let height = (trim.h * f64::from(SLIDE.0 * 2) / trim.w).round() as usize;
    let bottom = (SLIDE.1 as usize - height) / 2 + height;
    assert!(
        changed.iter().all(|&y| y >= bottom),
        "rows {:?}..{:?}, picture ends at {bottom}",
        changed.first(),
        changed.last()
    );
}

#[test]
fn the_cover_slide_is_the_front_board() {
    let album = scenes::album();
    let slide = cover_slide(&album, &photos(), &fonts(), WHITE, None)
        .unwrap()
        .expect("the parity album has a cover");
    assert_eq!(slide.dimensions(), (SLIDE.0 as i32, SLIDE.1 as i32).into());
    let view = album.cover_view().unwrap();
    let cover = album.cover_box().unwrap();
    let trim = view.preset.spread();
    let front = trim.w - cover.front_x();
    let scale = (f64::from(SLIDE.0) / front).min(f64::from(SLIDE.1) / trim.h);
    let fw = ((front * scale / 2.0).floor() * 2.0) as u32;
    let ppm = f64::from(fw) / front;
    let whole =
        render_trimmed(&view, 0, (trim.w * ppm).round() as u32, &photos(), &fonts()).unwrap();
    let (ww, px) = (whole.width() as usize, pixels(&whole));
    let start = (cover.front_x() * ppm).round() as usize;
    let fh = (trim.h * f64::from(fw) / front).round() as usize;
    let (x0, y0) = (
        (SLIDE.0 as usize - fw as usize) / 2,
        (SLIDE.1 as usize - fh) / 2,
    );
    let got = pixels(&slide);
    let sw = SLIDE.0 as usize;
    for (fx, fy) in [(0.5, 0.5), (0.25, 0.3), (0.8, 0.7)] {
        let x = (fx * f64::from(fw)) as usize;
        let y = (fy * fh as f64) as usize;
        let diff = at(&got, sw, x0 + x, y0 + y)
            .iter()
            .zip(at(&px, ww, start + x, y))
            .map(|(a, b)| a.abs_diff(b))
            .max()
            .unwrap();
        assert!(diff <= 2, "front ({fx}, {fy}) differs by {diff}");
    }
    let mut no_cover = album.clone();
    no_cover.cover = None;
    assert!(
        cover_slide(&no_cover, &photos(), &fonts(), WHITE, None)
            .unwrap()
            .is_none()
    );
}
