//! Technical measures of one photo for culling, taken from its 2048 px preview: how sharp it is,
//! how it is exposed, how noisy it is, and a small hash for finding near-duplicates. Pure
//! functions on pixels; judging a photo against the rest of its shoot is `judge`.

use image::{ImageFormat, RgbImage};

use crate::RenderError;

/// The grid the photo is split into to find its sharpest part (a sharp subject on a soft
/// background is sharp).
const TILES: usize = 4;
/// How many of the most detailed tiles count.
const TOP_TILES: usize = 3;
/// Pixels this bright or brighter (of 255) are clipped highlights; this dark or darker, shadows.
const CLIP_HIGH: u8 = 250;
const CLIP_LOW: u8 = 5;
/// The share of the flattest pixels the noise is measured on.
const FLAT_SHARE: f32 = 0.4;
/// A second difference along one direction ([-1, 2, -1]) turns noise of σ into variance 6σ².
const SECOND_DIFF_NOISE_GAIN: f32 = 6.0;
/// Directions: across, down and the two diagonals.
const DIRS: usize = 4;
/// A direction with less coarse detail than this share of the richest one is left out of the
/// acuity (a horizon has almost no vertical detail to judge).
const DIR_MIN_SHARE: f32 = 0.02;
/// The coarse level is the picture shrunk this many times. A camera shake smears detail over
/// several pixels but leaves coarser detail, so the gap must be wide enough to see it.
const COARSE: usize = 4;
/// Variance of the rounding to whole 0–255 values.
const QUANTISATION_VAR: f32 = 1.0 / 12.0;

/// What `measure` finds in one photo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Metrics {
    /// Fine detail in the most detailed tiles, noise taken out: the mean squared second
    /// difference of the luminance (0–255 scale). Depends on the subject; compare within a shoot.
    pub sharp: f32,
    /// Fine detail against coarse detail in the same tiles, in the softest direction (about
    /// 0–1; lower is softer), so camera shake counts. It hardly depends on how much there is in
    /// the picture, so it is the main sharpness measure.
    pub acuity: f32,
    /// Mean luminance, 0–1.
    pub luma: f32,
    /// The 5th and 95th percentiles of luminance, 0–1: where the shadows and the highlights
    /// sit. Exposure moves them much more than the subject does.
    pub shadows: f32,
    pub highlights: f32,
    /// Share of pixels with clipped highlights and with crushed shadows, 0–1.
    pub clip_high: f32,
    pub clip_low: f32,
    /// Noise as a standard deviation on the 0–255 luminance scale, from the flattest parts.
    pub noise: f32,
    /// Difference hash: 64 bits, each telling whether a cell of a 9 × 8 grid is brighter than its
    /// right neighbour. Near-duplicates differ in a few bits.
    pub hash: u64,
}

/// Measures one photo. Meant for previews (about 2048 px on the long side): the figures depend
/// on the scale, so photos are compared at the same size.
pub fn measure(img: &RgbImage) -> Metrics {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let luma = luminance(img);
    let exp = exposure(&luma);
    let noise = if w >= 3 && h >= 3 {
        noise_sigma(&luma, w, h)
    } else {
        0.0
    };
    let (sharp, acuity) = detail(&luma, w, h, noise);
    Metrics {
        sharp,
        acuity,
        luma: exp.mean,
        shadows: exp.shadows,
        highlights: exp.highlights,
        clip_high: exp.clip_high,
        clip_low: exp.clip_low,
        noise,
        hash: dhash(&luma, w, h),
    }
}

/// Decodes a JPEG (a cached preview) and measures it.
pub fn measure_jpeg(bytes: &[u8]) -> Result<Metrics, RenderError> {
    let img = image::load_from_memory_with_format(bytes, ImageFormat::Jpeg)
        .map_err(|e| RenderError::Decode(e.to_string()))?;
    Ok(measure(&img.into_rgb8()))
}

/// How many of the 64 hash bits differ: 0 for the same picture, about 32 for unrelated ones.
pub fn hash_distance(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

/// Rec. 709 luminance of every pixel, 0–255.
fn luminance(img: &RgbImage) -> Vec<u8> {
    img.pixels()
        .map(|p| {
            let [r, g, b] = p.0;
            ((54 * u32::from(r) + 183 * u32::from(g) + 19 * u32::from(b) + 128) >> 8) as u8
        })
        .collect()
}

#[derive(Default)]
struct Exposure {
    mean: f32,
    shadows: f32,
    highlights: f32,
    clip_high: f32,
    clip_low: f32,
}

fn exposure(luma: &[u8]) -> Exposure {
    if luma.is_empty() {
        return Exposure::default();
    }
    let mut hist = [0u32; 256];
    for &v in luma {
        hist[usize::from(v)] += 1;
    }
    let n = luma.len() as f32;
    let sum: u64 = hist
        .iter()
        .enumerate()
        .map(|(v, &c)| v as u64 * u64::from(c))
        .sum();
    let percentile = |share: f32| {
        let wanted = (n * share).ceil() as u32;
        let mut seen = 0;
        for (v, &c) in hist.iter().enumerate() {
            seen += c;
            if seen >= wanted {
                return v as f32 / 255.0;
            }
        }
        1.0
    };
    let count = |range: std::ops::RangeInclusive<usize>| hist[range].iter().sum::<u32>() as f32 / n;
    Exposure {
        mean: sum as f32 / n / 255.0,
        shadows: percentile(0.05),
        highlights: percentile(0.95),
        clip_high: count(usize::from(CLIP_HIGH)..=255),
        clip_low: count(0..=usize::from(CLIP_LOW)),
    }
}

/// Immerkær's fast noise estimate, on the flattest pixels only so that edges and texture are
/// not taken for noise.
fn noise_sigma(luma: &[u8], w: usize, h: usize) -> f32 {
    let at = |x: usize, y: usize| i32::from(luma[y * w + x]);
    // Gradient strength of every inner pixel, to pick the flat ones.
    let mut hist = vec![0u32; 511];
    let grad = |x: usize, y: usize| {
        ((at(x + 1, y) - at(x - 1, y)).abs() + (at(x, y + 1) - at(x, y - 1)).abs()) as usize
    };
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            hist[grad(x, y)] += 1;
        }
    }
    let inner = ((w - 2) * (h - 2)) as f32;
    let wanted = (inner * FLAT_SHARE).ceil() as u32;
    let mut seen = 0;
    let mut limit = 0;
    for (g, &count) in hist.iter().enumerate() {
        seen += count;
        limit = g;
        if seen >= wanted {
            break;
        }
    }
    let (mut sum, mut count) = (0u64, 0u64);
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            if grad(x, y) > limit {
                continue;
            }
            let m = at(x - 1, y - 1) - 2 * at(x, y - 1) + at(x + 1, y - 1) - 2 * at(x - 1, y)
                + 4 * at(x, y)
                - 2 * at(x + 1, y)
                + at(x - 1, y + 1)
                - 2 * at(x, y + 1)
                + at(x + 1, y + 1);
            sum += u64::from(m.unsigned_abs());
            count += 1;
        }
    }
    if count == 0 {
        return 0.0;
    }
    // The kernel's response to noise of σ has a mean absolute value of 6σ·√(2/π).
    (std::f32::consts::FRAC_PI_2).sqrt() * sum as f32 / (6.0 * count as f32)
}

/// Fine detail (second differences at full size) and its ratio to coarse detail (the same at
/// a quarter of the size), per direction, over the tiles with the most coarse detail. Noise is taken out.
fn detail(luma: &[u8], w: usize, h: usize, noise: f32) -> (f32, f32) {
    if w < 4 * COARSE || h < 4 * COARSE {
        return (0.0, 0.0);
    }
    let full: Vec<f32> = luma.iter().map(|&v| f32::from(v)).collect();
    let fine = tile_energy(&full, w, h);
    let (cw, ch) = (w / COARSE, h / COARSE);
    let mut small = vec![0.0f32; cw * ch];
    for y in 0..ch * COARSE {
        let row = &full[y * w..y * w + cw * COARSE];
        for (x, chunk) in row.as_chunks::<COARSE>().0.iter().enumerate() {
            small[(y / COARSE) * cw + x] += chunk.iter().sum::<f32>();
        }
    }
    let cells = (COARSE * COARSE) as f32;
    small.iter_mut().for_each(|v| *v /= cells);
    let coarse = tile_energy(&small, cw, ch);

    // 8-bit rounding is noise too (variance 1/12): it is all that is left in a very soft photo.
    let noise_var = (noise * noise).max(QUANTISATION_VAR) * SECOND_DIFF_NOISE_GAIN;
    let total = |e: &[f32; DIRS]| e.iter().sum::<f32>();
    let mut order: Vec<usize> = (0..TILES * TILES).collect();
    order.sort_by(|&a, &b| total(&coarse[b]).total_cmp(&total(&coarse[a])));
    let (mut f, mut c) = ([0.0f32; DIRS], [0.0f32; DIRS]);
    for &t in order.iter().take(TOP_TILES) {
        for d in 0..DIRS {
            f[d] += (fine[t][d] - noise_var).max(0.0);
            // Averaging n × n pixels divides the noise's variance by n².
            c[d] += (coarse[t][d] - noise_var / cells).max(0.0);
        }
    }
    let sharp = total(&f) / (TOP_TILES * DIRS) as f32;
    let richest = c.iter().copied().fold(0.0f32, f32::max);
    let acuity = (0..DIRS)
        .filter(|&d| richest > 1e-3 && c[d] >= DIR_MIN_SHARE * richest)
        .map(|d| f[d] / c[d])
        .fold(f32::INFINITY, f32::min);
    (sharp, if acuity.is_finite() { acuity } else { 0.0 })
}

/// Mean squared second difference in each direction, in each tile of a `TILES` × `TILES` grid.
fn tile_energy(px: &[f32], w: usize, h: usize) -> [[f32; DIRS]; TILES * TILES] {
    let mut sum = [[0.0f64; DIRS]; TILES * TILES];
    let mut count = [0u32; TILES * TILES];
    for y in 1..h - 1 {
        let ty = (y * TILES / h).min(TILES - 1);
        let row = y * w;
        for x in 1..w - 1 {
            let i = row + x;
            let c2 = 2.0 * px[i];
            let d = [
                c2 - px[i - 1] - px[i + 1],
                c2 - px[i - w] - px[i + w],
                c2 - px[i - w - 1] - px[i + w + 1],
                c2 - px[i - w + 1] - px[i + w - 1],
            ];
            let t = ty * TILES + (x * TILES / w).min(TILES - 1);
            for (s, v) in sum[t].iter_mut().zip(d) {
                *s += f64::from(v * v);
            }
            count[t] += 1;
        }
    }
    let mut out = [[0.0f32; DIRS]; TILES * TILES];
    for t in 0..TILES * TILES {
        if count[t] > 0 {
            for d in 0..DIRS {
                out[t][d] = (sum[t][d] / f64::from(count[t])) as f32;
            }
        }
    }
    out
}

/// Difference hash from a 9 × 8 grid of mean luminances.
fn dhash(luma: &[u8], w: usize, h: usize) -> u64 {
    if w == 0 || h == 0 {
        return 0;
    }
    let mut cells = [[0.0f64; 9]; 8];
    let mut counts = [[0u32; 9]; 8];
    for y in 0..h {
        let cy = y * 8 / h;
        for x in 0..w {
            let cx = x * 9 / w;
            cells[cy][cx] += f64::from(luma[y * w + x]);
            counts[cy][cx] += 1;
        }
    }
    let mut hash = 0u64;
    for (row, row_counts) in cells.iter().zip(&counts) {
        let mean = |i: usize| row[i] / f64::from(row_counts[i].max(1));
        for i in 0..8 {
            hash = (hash << 1) | u64::from(mean(i) > mean(i + 1));
        }
    }
    hash
}

#[cfg(test)]
#[path = "analysis_tests.rs"]
mod tests;
