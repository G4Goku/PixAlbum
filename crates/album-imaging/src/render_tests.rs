use std::path::{Path, PathBuf};

use image::{Rgb, RgbImage};
use moxcms::ColorProfile;

use super::*;
use crate::testkit;

fn write(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn pixels(jpeg: &[u8]) -> RgbImage {
    image::load_from_memory(jpeg).unwrap().to_rgb8()
}

/// Close enough after JPEG compression.
fn near(a: Rgb<u8>, b: [u8; 3]) -> bool {
    a.0.iter().zip(b).all(|(x, y)| x.abs_diff(y) <= 24)
}

fn flat(width: u32, height: u32, colour: [u8; 3]) -> Vec<u8> {
    colour.repeat((width * height) as usize)
}

#[test]
fn fits_the_long_edge_and_never_enlarges() {
    assert_eq!(fit(6000, 4000, 2048), (2048, 1365));
    assert_eq!(fit(4000, 6000, 2048), (1365, 2048));
    assert_eq!(fit(600, 400, 2048), (600, 400));
    assert_eq!(fit(9000, 3, 2048), (2048, 1));
}

#[test]
fn makes_a_preview_and_a_thumbnail() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "big.jpg", &testkit::jpeg(3000, 2000, 1));
    let r = render(&path, 1).unwrap();
    assert_eq!((r.width, r.height), (2048, 1365));
    assert_eq!(pixels(&r.preview).dimensions(), (2048, 1365));
    assert_eq!(pixels(&r.thumb).dimensions(), (256, 171));
}

#[test]
fn turns_the_photo_upright() {
    // Left half red, right half blue, as the camera stored it.
    let (w, h) = (64, 32);
    let mut rgb = Vec::new();
    for _ in 0..h {
        for x in 0..w {
            rgb.extend_from_slice(if x < w / 2 {
                &[255, 0, 0]
            } else {
                &[0, 0, 255]
            });
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let path = write(dir.path(), "side.jpg", &testkit::jpeg_from_rgb(w, h, &rgb));

    let as_stored = pixels(&render(&path, 1).unwrap().preview);
    assert_eq!(as_stored.dimensions(), (64, 32));
    assert!(near(*as_stored.get_pixel(4, 16), [255, 0, 0]));

    // EXIF 6: rotate 90° clockwise to display, so the stored left side ends up on top.
    let upright = render(&path, 6).unwrap();
    assert_eq!((upright.width, upright.height), (32, 64));
    let p = pixels(&upright.preview);
    assert!(near(*p.get_pixel(16, 4), [255, 0, 0]), "top is red");
    assert!(near(*p.get_pixel(16, 60), [0, 0, 255]), "bottom is blue");
}

#[test]
fn converts_wide_gamut_to_srgb() {
    let p3 = ColorProfile::new_display_p3().encode().unwrap();
    let mut pixel = RgbImage::from_raw(1, 1, vec![200, 60, 40]).unwrap();
    assert!(to_srgb(&mut pixel, &p3));
    let [r, g, _] = pixel.get_pixel(0, 0).0;
    assert!(
        r > 205 && g < 60,
        "P3 red is more saturated in sRGB, got {r},{g}"
    );

    let srgb = ColorProfile::new_srgb().encode().unwrap();
    let mut same = RgbImage::from_raw(1, 1, vec![200, 60, 40]).unwrap();
    assert!(to_srgb(&mut same, &srgb));
    assert!(
        same.get_pixel(0, 0)
            .0
            .iter()
            .zip([200u8, 60, 40])
            .all(|(a, b)| a.abs_diff(b) <= 1)
    );

    let mut untouched = RgbImage::from_raw(1, 1, vec![200, 60, 40]).unwrap();
    assert!(!to_srgb(&mut untouched, b"not a profile"));
    assert_eq!(untouched.get_pixel(0, 0).0, [200, 60, 40]);
}

#[test]
fn uses_the_embedded_profile() {
    let dir = tempfile::tempdir().unwrap();
    let plain = testkit::jpeg_from_rgb(16, 16, &flat(16, 16, [200, 60, 40]));
    let p3 = ColorProfile::new_display_p3().encode().unwrap();
    let tagged = write(dir.path(), "p3.jpg", &testkit::with_icc(&plain, &p3));
    let plain = write(dir.path(), "plain.jpg", &plain);

    let red = |path: &Path| pixels(&render(path, 1).unwrap().preview).get_pixel(8, 8).0[0];
    assert!(red(&tagged) >= red(&plain) + 5, "P3 pixels were converted");
}

#[test]
fn reports_unreadable_photos() {
    let dir = tempfile::tempdir().unwrap();
    let broken = write(dir.path(), "broken.jpg", b"\xFF\xD8\xFF not really a jpeg");
    assert!(matches!(render(&broken, 1), Err(RenderError::Decode(_))));
    assert!(matches!(
        render(&dir.path().join("gone.jpg"), 1),
        Err(RenderError::Io(_))
    ));
}
