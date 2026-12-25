//! Test pictures for culling: textured scenes, and the faults a camera makes (blur, motion,
//! wrong exposure, noise) or a burst gives (shifted and cropped near-copies), with known labels.
//! Pure Rust, deterministic for a seed. Only for tests and benches (`testkit`).

use image::{Rgb, RgbImage, imageops};

/// One fault applied to a picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Degrade {
    /// Gaussian blur of this standard deviation, in pixels (a lens out of focus).
    Blur(f32),
    /// Horizontal motion blur over this many pixels.
    Motion(u32),
    /// Exposure change in stops (negative darker).
    Exposure(f32),
    /// Gaussian noise of this standard deviation (0–255 scale), per channel.
    Noise(f32),
    /// The camera moved by this many pixels.
    Shift(i32, i32),
    /// The middle share of the frame, enlarged back to full size (a tighter framing).
    Crop(f32),
}

/// A small deterministic random source (xorshift).
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    /// 0–1.
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// Standard normal (Box–Muller).
    fn normal(&mut self) -> f32 {
        let u = self.unit().max(1e-7);
        let v = self.unit();
        (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
    }
}

/// A scene with something of everything a photo has: a graded sky, solid shapes with hard edges,
/// and fine texture whose amount varies with the seed (some scenes are mostly smooth).
pub fn textured_scene(seed: u64, w: u32, h: u32) -> RgbImage {
    let mut rng = Rng::new(seed);
    let top = [rng.unit(), rng.unit(), rng.unit()];
    let bottom = [rng.unit(), rng.unit(), rng.unit()];
    let texture = 0.15 + 0.85 * rng.unit();
    let shapes: Vec<(f32, f32, f32, [f32; 3], bool)> = (0..6 + (rng.next() % 10) as usize)
        .map(|_| {
            let r = 0.04 + 0.18 * rng.unit();
            let colour = [rng.unit(), rng.unit(), rng.unit()];
            (rng.unit(), rng.unit(), r, colour, rng.unit() < 0.5)
        })
        .collect();
    // Value-noise lattice for the texture.
    let cells = 64usize;
    let lattice: Vec<f32> = (0..(cells + 1) * (cells + 1))
        .map(|_| rng.unit() - 0.5)
        .collect();
    let noise_at = |u: f32, v: f32, scale: f32| {
        let (x, y) = (u * scale, v * scale);
        let (x0, y0) = (x.floor() as usize % cells, y.floor() as usize % cells);
        let (fx, fy) = (x.fract(), y.fract());
        let p = |i: usize, j: usize| lattice[(j % cells) * (cells + 1) + i % cells];
        let a = p(x0, y0) + (p(x0 + 1, y0) - p(x0, y0)) * fx;
        let b = p(x0, y0 + 1) + (p(x0 + 1, y0 + 1) - p(x0, y0 + 1)) * fx;
        a + (b - a) * fy
    };
    let aspect = w as f32 / h as f32;
    RgbImage::from_fn(w, h, |x, y| {
        let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
        let mut c = [0.0f32; 3];
        for k in 0..3 {
            c[k] = top[k] + (bottom[k] - top[k]) * v;
        }
        for &(cx, cy, r, colour, square) in &shapes {
            let (dx, dy) = ((u - cx) * aspect, v - cy);
            let inside = if square {
                dx.abs() < r && dy.abs() < r
            } else {
                dx * dx + dy * dy < r * r
            };
            if inside {
                c = colour;
            }
        }
        let t = texture
            * (0.5 * noise_at(u, v, 300.0)
                + 0.3 * noise_at(u, v, 120.0)
                + 0.2 * noise_at(u, v, 40.0));
        Rgb(c.map(|k| ((k + t * 0.5).clamp(0.0, 1.0) * 255.0).round() as u8))
    })
}

/// Applies `fault` to `img`. Noise is seeded by `seed`.
pub fn degrade(img: &RgbImage, fault: Degrade, seed: u64) -> RgbImage {
    match fault {
        Degrade::Blur(sigma) => {
            let kernel = gaussian(sigma);
            convolve(&convolve(img, &kernel, true), &kernel, false)
        }
        Degrade::Motion(len) => box_blur(img, len.max(1) as usize, true),
        Degrade::Exposure(stops) => {
            let gain = 2f32.powf(stops);
            let mut out = img.clone();
            for p in out.pixels_mut() {
                for v in &mut p.0 {
                    let linear = (f32::from(*v) / 255.0).powf(2.2) * gain;
                    *v = (linear.min(1.0).powf(1.0 / 2.2) * 255.0).round() as u8;
                }
            }
            out
        }
        Degrade::Noise(sigma) => {
            let mut rng = Rng::new(seed ^ 0x5EED);
            let mut out = img.clone();
            for p in out.pixels_mut() {
                for v in &mut p.0 {
                    *v = (f32::from(*v) + rng.normal() * sigma)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                }
            }
            out
        }
        Degrade::Shift(dx, dy) => {
            let (w, h) = (img.width() as i32, img.height() as i32);
            RgbImage::from_fn(img.width(), img.height(), |x, y| {
                let sx = (x as i32 - dx).clamp(0, w - 1) as u32;
                let sy = (y as i32 - dy).clamp(0, h - 1) as u32;
                *img.get_pixel(sx, sy)
            })
        }
        Degrade::Crop(share) => {
            let share = share.clamp(0.1, 1.0);
            let (w, h) = (img.width(), img.height());
            let (cw, ch) = (
                ((w as f32 * share) as u32).max(1),
                ((h as f32 * share) as u32).max(1),
            );
            let view = imageops::crop_imm(img, (w - cw) / 2, (h - ch) / 2, cw, ch).to_image();
            imageops::resize(&view, w, h, imageops::FilterType::Lanczos3)
        }
    }
}

/// A normalised Gaussian kernel reaching 3σ either side.
fn gaussian(sigma: f32) -> Vec<f32> {
    let sigma = sigma.max(0.05);
    let r = (3.0 * sigma).ceil() as i32;
    let k: Vec<f32> = (-r..=r)
        .map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp())
        .collect();
    let sum: f32 = k.iter().sum();
    k.into_iter().map(|v| v / sum).collect()
}

/// Convolves rows (`horizontal`) or columns with an odd kernel, edges clamped.
fn convolve(img: &RgbImage, kernel: &[f32], horizontal: bool) -> RgbImage {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let (len, lines) = if horizontal { (w, h) } else { (h, w) };
    let r = (kernel.len() / 2) as isize;
    let src = img.as_raw();
    let mut out = vec![0u8; src.len()];
    let index = |line: usize, i: usize| {
        if horizontal {
            (line * w + i) * 3
        } else {
            (i * w + line) * 3
        }
    };
    for line in 0..lines {
        for i in 0..len {
            let mut acc = [0.0f32; 3];
            for (k, &weight) in kernel.iter().enumerate() {
                let j = (i as isize + k as isize - r).clamp(0, len as isize - 1) as usize;
                let p = index(line, j);
                for (c, a) in acc.iter_mut().enumerate() {
                    *a += weight * f32::from(src[p + c]);
                }
            }
            let p = index(line, i);
            for (c, a) in acc.iter().enumerate() {
                out[p + c] = a.round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    RgbImage::from_raw(w as u32, h as u32, out).expect("same size")
}

/// A running-sum box blur of width `d` along rows (`horizontal`) or columns, edges clamped.
fn box_blur(img: &RgbImage, d: usize, horizontal: bool) -> RgbImage {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let (len, lines) = if horizontal { (w, h) } else { (h, w) };
    let src = img.as_raw();
    let mut out = vec![0u8; src.len()];
    let index = |line: usize, i: usize| {
        if horizontal {
            (line * w + i) * 3
        } else {
            (i * w + line) * 3
        }
    };
    let before = d / 2;
    let after = d - 1 - before;
    for line in 0..lines {
        for ch in 0..3 {
            let get =
                |i: isize| u32::from(src[index(line, i.clamp(0, len as isize - 1) as usize) + ch]);
            let mut sum: u32 = (-(before as isize)..=after as isize).map(get).sum();
            for i in 0..len {
                out[index(line, i) + ch] = ((sum + d as u32 / 2) / d as u32) as u8;
                sum += get(i as isize + after as isize + 1);
                sum -= get(i as isize - before as isize);
            }
        }
    }
    RgbImage::from_raw(w as u32, h as u32, out).expect("same size")
}
