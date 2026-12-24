//! The generated originals: a 16-bit gradient and a sharpness star.

use std::path::Path;

pub fn hsv(h: f64, s: f64, v: f64) -> [f64; 3] {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [r + v - c, g + v - c, b + v - c]
}

/// A 16-bit sRGB PNG: a grey ramp above a hue sweep.
pub fn gradient(path: &Path) {
    let (w, h) = (2300u32, 1000u32);
    let mut data = Vec::with_capacity((w * h * 6) as usize);
    for y in 0..h {
        for x in 0..w {
            let t = f64::from(x) / f64::from(w - 1);
            let rgb = if y < h / 2 {
                [t; 3]
            } else {
                hsv(t * 359.9, 0.75, 0.9)
            };
            for v in rgb {
                data.extend(((v * 65535.0).round() as u16).to_be_bytes());
            }
        }
    }
    write_png(path, w, h, png::BitDepth::Sixteen, &data);
}

/// A Siemens star of 72 spokes, 4 × 4 supersampled, black on white.
pub fn star(path: &Path) {
    let n = 2000u32;
    let c = f64::from(n) / 2.0;
    let mut data = Vec::with_capacity((n * n * 3) as usize);
    for y in 0..n {
        for x in 0..n {
            let mut ink = 0.0_f64;
            for k in 0..16 {
                let dx = f64::from(x) + (f64::from(k % 4) + 0.5) / 4.0 - c;
                let dy = f64::from(y) + (f64::from(k / 4) + 0.5) / 4.0 - c;
                let inside = dx.hypot(dy) < c * 0.96;
                let spoke =
                    ((dy.atan2(dx) + std::f64::consts::PI) / (std::f64::consts::TAU / 72.0)) as u32;
                if inside && spoke.is_multiple_of(2) {
                    ink += 1.0 / 16.0;
                }
            }
            let v = (255.0 * (1.0 - ink)).round() as u8;
            data.extend([v, v, v]);
        }
    }
    write_png(path, n, n, png::BitDepth::Eight, &data);
}

fn write_png(path: &Path, w: u32, h: u32, depth: png::BitDepth, data: &[u8]) {
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut encoder = png::Encoder::new(file, w, h);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(depth);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(data)
        .unwrap();
}
