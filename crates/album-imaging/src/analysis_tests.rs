use super::*;
use crate::degrade::{Degrade, degrade, textured_scene};

/// Preview-sized scenes are slow in debug builds; a smaller size keeps the same behaviour.
const W: u32 = 768;
const H: u32 = 512;

fn scene(seed: u64) -> RgbImage {
    textured_scene(seed, W, H)
}

#[test]
fn sharpness_falls_as_blur_grows() {
    for seed in [1, 2, 3] {
        let img = scene(seed);
        let acuity: Vec<f32> = [0.0, 0.7, 1.0, 2.0]
            .iter()
            .map(|&s| {
                let blurred = if s == 0.0 {
                    img.clone()
                } else {
                    degrade(&img, Degrade::Blur(s), 0)
                };
                measure(&blurred).acuity
            })
            .collect();
        assert!(
            acuity.windows(2).all(|w| w[0] > w[1]),
            "seed {seed}: {acuity:?}"
        );
        // Past a couple of pixels everything is plainly soft: far below the sharp original.
        for sigma in [3.0, 5.0] {
            let soft = measure(&degrade(&img, Degrade::Blur(sigma), 0)).acuity;
            assert!(
                soft < acuity[0] * 0.4,
                "seed {seed}: blur {sigma} gives {soft}"
            );
        }
        let moved = measure(&degrade(&img, Degrade::Motion(12), 0)).acuity;
        assert!(
            moved < acuity[0] * 0.6,
            "seed {seed}: motion {moved} vs {}",
            acuity[0]
        );
    }
}

#[test]
fn exposure_moves_luma_and_clipping() {
    let img = scene(4);
    let base = measure(&img);
    let dark = measure(&degrade(&img, Degrade::Exposure(-2.5), 0));
    let bright = measure(&degrade(&img, Degrade::Exposure(2.0), 0));
    assert!(dark.luma < base.luma && base.luma < bright.luma);
    assert!(bright.clip_high > base.clip_high);
    assert!(dark.clip_low >= base.clip_low);
}

#[test]
fn noise_is_measured_in_step_with_what_was_added() {
    let img = degrade(&scene(5), Degrade::Blur(1.0), 0);
    let base = measure(&img).noise;
    let some = measure(&degrade(&img, Degrade::Noise(6.0), 1)).noise;
    let more = measure(&degrade(&img, Degrade::Noise(14.0), 1)).noise;
    assert!(base < some && some < more, "{base} {some} {more}");
    // Luminance mixes three channels of independent noise, so it carries about 0.6σ.
    assert!((more - 14.0 * 0.6).abs() < 4.0, "{more}");
    // Noise does not pass for sharpness: the noise term is taken out.
    let clean = measure(&img).acuity;
    let noisy = measure(&degrade(&img, Degrade::Noise(10.0), 2)).acuity;
    assert!(noisy < clean * 1.6, "{clean} {noisy}");
}

#[test]
fn near_copies_hash_close_and_other_scenes_far() {
    let img = scene(6);
    let h = measure(&img).hash;
    for fault in [
        Degrade::Shift(8, 4),
        Degrade::Crop(0.96),
        Degrade::Exposure(0.4),
        Degrade::Blur(1.5),
    ] {
        let d = hash_distance(h, measure(&degrade(&img, fault, 0)).hash);
        assert!(d <= 10, "{fault:?}: {d}");
    }
    let far: Vec<u32> = (10..16)
        .map(|s| hash_distance(h, measure(&scene(s)).hash))
        .collect();
    assert!(far.iter().all(|&d| d > 16), "{far:?}");
}

#[test]
fn measures_are_repeatable_and_survive_tiny_pictures() {
    let img = scene(7);
    assert_eq!(measure(&img), measure(&img));
    let tiny = RgbImage::new(2, 2);
    let m = measure(&tiny);
    assert_eq!((m.sharp, m.acuity, m.noise), (0.0, 0.0, 0.0));
    assert!(measure_jpeg(b"not a jpeg").is_err());
}
