//! Structural similarity of two RGBA images of the same size, written here because `dssim` is
//! AGPL. Mirrors `packages/renderer/test/ssim.ts`: 8 × 8 windows every 4 px on each of R, G, B;
//! the result is the lowest of the three channel means (1 = identical).

const WINDOW: usize = 8;
const STEP: usize = 4;
const C1: f64 = (0.01 * 255.0) * (0.01 * 255.0);
const C2: f64 = (0.03 * 255.0) * (0.03 * 255.0);

pub fn ssim(a: &[u8], b: &[u8], width: usize, height: usize) -> f64 {
    assert_eq!(a.len(), width * height * 4, "first image size");
    assert_eq!(b.len(), width * height * 4, "second image size");
    if width < WINDOW || height < WINDOW {
        return if a == b { 1.0 } else { 0.0 };
    }
    (0..3)
        .map(|channel| channel_ssim(a, b, width, height, channel))
        .fold(1.0, f64::min)
}

fn channel_ssim(a: &[u8], b: &[u8], width: usize, height: usize, channel: usize) -> f64 {
    let n = (WINDOW * WINDOW) as f64;
    let mut total = 0.0;
    let mut windows = 0usize;
    for y0 in (0..=height - WINDOW).step_by(STEP) {
        for x0 in (0..=width - WINDOW).step_by(STEP) {
            let (mut sa, mut sb, mut saa, mut sbb, mut sab) = (0.0, 0.0, 0.0, 0.0, 0.0);
            for y in y0..y0 + WINDOW {
                for x in x0..x0 + WINDOW {
                    let i = (y * width + x) * 4 + channel;
                    let (va, vb) = (f64::from(a[i]), f64::from(b[i]));
                    sa += va;
                    sb += vb;
                    saa += va * va;
                    sbb += vb * vb;
                    sab += va * vb;
                }
            }
            let (ma, mb) = (sa / n, sb / n);
            let va = saa / n - ma * ma;
            let vb = sbb / n - mb * mb;
            let cov = sab / n - ma * mb;
            total += ((2.0 * ma * mb + C1) * (2.0 * cov + C2))
                / ((ma * ma + mb * mb + C1) * (va + vb + C2));
            windows += 1;
        }
    }
    total / windows as f64
}

#[cfg(test)]
mod tests {
    use super::ssim;

    fn image(w: usize, h: usize, f: impl Fn(usize, usize) -> u8) -> Vec<u8> {
        (0..w * h)
            .flat_map(|i| {
                let v = f(i % w, i / w);
                [v, v, v, 255]
            })
            .collect()
    }

    #[test]
    fn identical_images_score_one_and_different_ones_less() {
        let a = image(32, 24, |x, y| ((x * 7 + y * 3) % 256) as u8);
        assert!((ssim(&a, &a, 32, 24) - 1.0).abs() < 1e-12);
        let noisy = image(32, 24, |x, y| {
            ((x * 7 + y * 3) % 256) as u8 ^ ((x * y) % 5) as u8
        });
        let s = ssim(&a, &noisy, 32, 24);
        assert!(s < 1.0 && s > 0.8, "{s}");
        let flat = image(32, 24, |_, _| 128);
        assert!(ssim(&a, &flat, 32, 24) < 0.2);
    }
}
