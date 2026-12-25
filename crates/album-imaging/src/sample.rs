//! The sample project's photos: generated colour art (a sky, a sun or moon, layered hills) with
//! the metadata a real shoot carries, so a new user can try culling, Auto Build, the editor and
//! export without photos of their own. Made on demand, nothing bundled; the same index always
//! gives the same bytes.

use std::f32::consts::TAU;

use image::codecs::jpeg::JpegEncoder;
use image::{ExtendedColorType, RgbImage};

use crate::embed::{with_capture, with_xmp, xmp_packet};

/// Photos in the sample shoot.
pub const SAMPLE_COUNT: usize = 40;
/// The camera written into each photo's EXIF.
pub const SAMPLE_CAMERA: (&str, &str) = ("PixAlbum", "PixAlbum Sample");
const DAY: &str = "2026:06:14";
const CHAPTERS: usize = 4;
/// Each chapter's first photo, minutes after midnight: getting ready, ceremony, family, evening.
const CHAPTER_START: [u32; CHAPTERS] = [9 * 60, 11 * 60 + 30, 15 * 60, 19 * 60];

/// A photo's name, size and metadata, without its pixels.
#[derive(Debug, Clone, PartialEq)]
pub struct SampleMeta {
    pub name: String,
    pub width: u32,
    pub height: u32,
    /// EXIF form, "2026:06:14 09:02:00".
    pub captured: String,
    pub rating: Option<i8>,
    pub label: Option<&'static str>,
    pub keywords: Vec<&'static str>,
}

/// One generated photo: its file name and JPEG bytes (EXIF and XMP inside).
#[derive(Debug, Clone)]
pub struct SamplePhoto {
    pub name: String,
    pub jpeg: Vec<u8>,
}

/// Which chapter photo `i` belongs to.
pub fn sample_chapter(i: usize) -> usize {
    (i * CHAPTERS / SAMPLE_COUNT).min(CHAPTERS - 1)
}

/// The metadata of photo `i` (0-based, below `SAMPLE_COUNT`).
pub fn sample_meta(i: usize) -> SampleMeta {
    let chapter = sample_chapter(i);
    let first = (0..i).find(|&j| sample_chapter(j) == chapter).unwrap_or(i);
    // 2 to 5 minutes between photos, varied but fixed.
    let minutes: u32 = (first..i).map(|j| 2 + (j as u32 * 7) % 4).sum();
    let t = CHAPTER_START[chapter] + minutes;
    let portrait = i % 5 == 4;
    let mut keywords = Vec::new();
    if i.is_multiple_of(3) {
        keywords.push("family");
    }
    if i.is_multiple_of(2) {
        keywords.push("couple");
    }
    if i % 7 == 3 {
        keywords.push("decor");
    }
    SampleMeta {
        name: format!("EVT_{:03}.jpg", i + 1),
        width: if portrait { 2000 } else { 3000 },
        height: if portrait { 3000 } else { 2000 },
        captured: format!("{DAY} {:02}:{:02}:{:02}", t / 60, t % 60, (i * 13) % 60),
        rating: (i % 3 == 1).then(|| [3, 4, 5][(i / 3) % 3]),
        label: (i % 6 == 5).then_some("Green"),
        keywords,
    }
}

/// Photo `i` with its pixels, as a JPEG with EXIF (time, camera) and XMP (stars, label,
/// keywords).
pub fn sample_photo(i: usize) -> SamplePhoto {
    let meta = sample_meta(i);
    let image = paint(i, meta.width, meta.height);
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 90)
        .encode(
            image.as_raw(),
            meta.width,
            meta.height,
            ExtendedColorType::Rgb8,
        )
        .expect("encode a sample photo");
    let packet = xmp_packet(meta.rating, meta.label, &meta.keywords);
    let jpeg = with_xmp(&jpeg, &packet);
    let jpeg = with_capture(&jpeg, &meta.captured, SAMPLE_CAMERA.0, SAMPLE_CAMERA.1);
    SamplePhoto {
        name: meta.name,
        jpeg,
    }
}

type Rgb = [f32; 3];

/// A chapter's colours: sky top and bottom, the sun or moon, and three hill layers far to near.
struct Palette {
    sky: (Rgb, Rgb),
    sun: Rgb,
    hills: [Rgb; 3],
}

const PALETTES: [Palette; CHAPTERS] = [
    // Morning: peach and rose.
    Palette {
        sky: ([247.0, 205.0, 178.0], [252.0, 236.0, 214.0]),
        sun: [255.0, 246.0, 222.0],
        hills: [
            [219.0, 160.0, 150.0],
            [176.0, 112.0, 116.0],
            [112.0, 66.0, 78.0],
        ],
    },
    // Ceremony: gold and maroon.
    Palette {
        sky: ([232.0, 178.0, 92.0], [250.0, 224.0, 160.0]),
        sun: [255.0, 240.0, 190.0],
        hills: [
            [196.0, 120.0, 70.0],
            [140.0, 62.0, 52.0],
            [86.0, 28.0, 36.0],
        ],
    },
    // Family: teal and green.
    Palette {
        sky: ([126.0, 186.0, 196.0], [214.0, 236.0, 226.0]),
        sun: [255.0, 252.0, 236.0],
        hills: [
            [120.0, 168.0, 150.0],
            [66.0, 124.0, 108.0],
            [28.0, 74.0, 66.0],
        ],
    },
    // Evening: violet and deep blue, with a moon.
    Palette {
        sky: ([42.0, 38.0, 92.0], [168.0, 96.0, 138.0]),
        sun: [250.0, 236.0, 212.0],
        hills: [[96.0, 70.0, 124.0], [58.0, 42.0, 92.0], [24.0, 20.0, 52.0]],
    },
];

/// A small hash for repeatable variety: 0..1 from `i` and `salt`.
fn unit(i: usize, salt: u32) -> f32 {
    let mut x = (i as u32).wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65535.0
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn paint(i: usize, width: u32, height: u32) -> RgbImage {
    let p = &PALETTES[sample_chapter(i)];
    let (w, h) = (width as f32, height as f32);
    let short = w.min(h);
    let sun_x = w * (0.2 + 0.6 * unit(i, 1));
    let sun_y = h * (0.18 + 0.22 * unit(i, 2));
    let sun_r = short * (0.06 + 0.05 * unit(i, 3));
    // Each hill layer's ridge, one height per column: two waves, seeded per photo and layer.
    let ridges: Vec<Vec<f32>> = (0..3)
        .map(|k| {
            let base = h * (0.52 + 0.13 * k as f32 + 0.06 * unit(i, 10 + k));
            // Wave height and count follow the short side, so portraits get as many gentle
            // hills per unit of width as landscapes.
            let amp = short * (0.05 + 0.04 * unit(i, 20 + k));
            let across = w / short / 1.5;
            let (f1, f2) = (
                (1.5 + 2.5 * unit(i, 30 + k)) * across,
                (4.0 + 5.0 * unit(i, 40 + k)) * across,
            );
            let (p1, p2) = (TAU * unit(i, 50 + k), TAU * unit(i, 60 + k));
            (0..width)
                .map(|x| {
                    let u = x as f32 / w * TAU;
                    base - amp * ((u * f1 + p1).sin() + 0.35 * (u * f2 + p2).sin())
                })
                .collect()
        })
        .collect();
    let mut img = RgbImage::new(width, height);
    for (x, y, px) in img.enumerate_pixels_mut() {
        let (fx, fy) = (x as f32, y as f32);
        let mut c = mix(p.sky.0, p.sky.1, (fy / h).powf(0.8));
        let d = ((fx - sun_x).powi(2) + (fy - sun_y).powi(2)).sqrt();
        // A soft glow round the disc, then the disc with an anti-aliased edge.
        c = mix(c, p.sun, 0.45 * (-(d / (sun_r * 3.0)).powi(2)).exp());
        c = mix(c, p.sun, (sun_r - d + 1.0).clamp(0.0, 1.0));
        for (k, ridge) in ridges.iter().enumerate() {
            let top = ridge[x as usize];
            if fy >= top {
                // Lighter towards the ridge, as haze does.
                let haze = (1.0 - ((fy - top) / (h * 0.25)).min(1.0)) * 0.18;
                c = mix(
                    mix(p.hills[k], p.sky.1, haze),
                    c,
                    (top + 1.0 - fy).clamp(0.0, 1.0),
                );
            }
        }
        // A little grain, so smooth gradients don't band.
        let grain = (unit(x as usize * 7919 + y as usize, i as u32) - 0.5) * 6.0;
        *px = image::Rgb(c.map(|v| (v + grain).clamp(0.0, 255.0) as u8));
    }
    img
}

#[cfg(test)]
#[path = "sample_tests.rs"]
mod tests;
