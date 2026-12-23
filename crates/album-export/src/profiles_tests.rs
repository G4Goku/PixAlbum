use lcms2::{PixelFormat, Profile, ProfileClassSignature, Transform};

use super::*;
use crate::lab::delta_e00;

/// Device RGB in `space` to D50 XYZ (relative colorimetric), as the profile describes it.
fn xyz(space: RgbSpace, rgb: [f64; 3]) -> [f64; 3] {
    let t: Transform<[f64; 3], [f64; 3]> = Transform::new(
        &Profile::new_icc(space.icc()).unwrap(),
        PixelFormat::RGB_DBL,
        &Profile::new_xyz(),
        PixelFormat::XYZ_DBL,
        lcms2::Intent::RelativeColorimetric,
    )
    .unwrap();
    let mut out = [[0.0; 3]];
    t.transform_pixels(&[rgb], &mut out);
    out[0]
}

fn grid() -> Vec<[f64; 3]> {
    let steps = [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0];
    let mut out = Vec::new();
    for r in steps {
        for g in steps {
            for b in steps {
                out.push([r, g, b]);
            }
        }
    }
    out
}

#[test]
fn built_in_profiles_parse_back() {
    for space in RgbSpace::ALL {
        let p = ColorProfile::from_icc(space.icc().to_vec()).unwrap();
        assert_eq!(p.description(), space.description());
        assert_eq!(p.builtin(), Some(space));
        let raw = Profile::new_icc(space.icc()).unwrap();
        assert!(
            (raw.version() - 2.1).abs() < 1e-6,
            "{space:?} is v{}",
            raw.version()
        );
        assert_eq!(raw.device_class(), ProfileClassSignature::DisplayClass);
        assert!(raw.is_matrix_shaper());
        // One JPEG APP2 segment holds up to 65,519 bytes of profile.
        assert!(
            space.icc().len() < 65_519,
            "{space:?} profile is {} bytes",
            space.icc().len()
        );
    }
}

#[test]
fn primaries_match_the_published_colorants() {
    // D50-adapted colorants of each space (Bradford), as the reference profiles carry them.
    let cases = [
        (
            RgbSpace::Srgb,
            [
                [0.4361, 0.2225, 0.0139],
                [0.3851, 0.7169, 0.0971],
                [0.1431, 0.0606, 0.7142],
            ],
        ),
        (
            RgbSpace::AdobeRgb,
            [
                [0.6097, 0.3111, 0.0195],
                [0.2053, 0.6257, 0.0609],
                [0.1492, 0.0632, 0.7446],
            ],
        ),
        (
            RgbSpace::DisplayP3,
            [
                [0.5151, 0.2412, -0.0011],
                [0.2920, 0.6922, 0.0419],
                [0.1571, 0.0666, 0.7841],
            ],
        ),
    ];
    for (space, colorants) in cases {
        for (i, want) in colorants.iter().enumerate() {
            let mut rgb = [0.0; 3];
            rgb[i] = 1.0;
            let got = xyz(space, rgb);
            for c in 0..3 {
                assert!(
                    (got[c] - want[c]).abs() < 0.002,
                    "{space:?} primary {i}: {got:?} vs {want:?}"
                );
            }
        }
        let white = xyz(space, [1.0; 3]);
        assert!(
            (white[0] - 0.9642).abs() < 0.001
                && (white[1] - 1.0).abs() < 0.001
                && (white[2] - 0.8249).abs() < 0.001
        );
    }
}

#[test]
fn adobe_rgb_uses_its_gamma() {
    // A neutral at 0.5 has Y = 0.5 ^ (563/256).
    let y = xyz(RgbSpace::AdobeRgb, [0.5; 3])[1];
    assert!((y - 0.5f64.powf(563.0 / 256.0)).abs() < 1e-4, "{y}");
}

#[test]
fn our_srgb_matches_littlecms_srgb() {
    let theirs = ColorProfile::from_icc(Profile::new_srgb().icc().unwrap()).unwrap();
    let ours = RgbSpace::Srgb.profile();
    let (a, b) = (to_lab(&theirs, &grid()), to_lab(&ours, &grid()));
    let worst = a
        .iter()
        .zip(&b)
        .map(|(x, y)| delta_e00(*x, *y))
        .fold(0.0, f64::max);
    assert!(worst < 0.05, "worst ΔE00 {worst}");
}

#[test]
fn white_and_black_stay_white_and_black() {
    for space in RgbSpace::ALL {
        let lab = to_lab(&space.profile(), &[[1.0; 3], [0.0; 3]]);
        assert!(
            (lab[0].l - 100.0).abs() < 0.01 && lab[0].a.abs() < 0.01 && lab[0].b.abs() < 0.01,
            "{space:?} {:?}",
            lab[0]
        );
        assert!(lab[1].l.abs() < 0.01, "{space:?} {:?}", lab[1]);
    }
}

#[test]
fn srgb_survives_a_round_trip_through_the_wider_spaces() {
    let srgb = RgbSpace::Srgb.profile();
    let src = grid();
    let bytes: Vec<u8> = src.iter().flatten().flat_map(|v| v.to_ne_bytes()).collect();
    for wide in [RgbSpace::AdobeRgb, RgbSpace::DisplayP3] {
        let wide = wide.profile();
        let there = Conversion::new(
            &srgb,
            Pixels::RgbF64,
            &wide,
            Pixels::RgbF64,
            Intent::Relative,
        )
        .unwrap();
        let back = Conversion::new(
            &wide,
            Pixels::RgbF64,
            &srgb,
            Pixels::RgbF64,
            Intent::Relative,
        )
        .unwrap();
        let mut mid = vec![0; bytes.len()];
        let mut out = vec![0; bytes.len()];
        there.apply(&bytes, &mut mid);
        back.apply(&mid, &mut out);
        let got: Vec<f64> = out
            .chunks(8)
            .map(|c| f64::from_ne_bytes(c.try_into().unwrap()))
            .collect();
        let worst = got
            .iter()
            .zip(src.iter().flatten())
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f64::max);
        assert!(worst < 1e-3, "{}: worst {worst}", wide.description());
    }
}

#[test]
fn the_same_profile_converts_to_itself() {
    let p = RgbSpace::AdobeRgb.profile();
    let c = Conversion::new(&p, Pixels::Rgb8, &p, Pixels::Rgb8, Intent::Relative).unwrap();
    let src: Vec<u8> = (0..=255).flat_map(|v| [v, 255 - v, v / 2]).collect();
    let mut dst = vec![0; src.len()];
    c.apply(&src, &mut dst);
    assert_eq!(src, dst);
    assert!(p.same_as(&RgbSpace::AdobeRgb.profile()) && !p.same_as(&RgbSpace::Srgb.profile()));
}

#[test]
fn alpha_passes_through_and_half_floats_read() {
    let p = RgbSpace::Srgb.profile();
    let c = Conversion::new(&p, Pixels::Rgba8, &p, Pixels::Rgba8, Intent::Relative).unwrap();
    let mut px = vec![10, 20, 30, 77];
    c.apply_in_place(&mut px);
    assert_eq!(px, [10, 20, 30, 77]);

    // Half floats 1.0, 0.5, 0.0, alpha 1.0.
    let half: Vec<u8> = [0x3C00u16, 0x3800, 0, 0x3C00]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    let c = Conversion::new(&p, Pixels::RgbaF16, &p, Pixels::Rgb8, Intent::Relative).unwrap();
    let mut out = [0u8; 3];
    c.apply(&half, &mut out);
    assert_eq!(out[0], 255);
    assert!((127..=128).contains(&out[1]), "{}", out[1]);
    assert_eq!(out[2], 0);
}

#[test]
fn only_readable_rgb_profiles_are_accepted() {
    assert!(ColorProfile::from_icc(b"not a profile".to_vec()).is_err());
    let gray = Profile::new_gray(
        &CIExyY {
            x: 0.3127,
            y: 0.3290,
            Y: 1.0,
        },
        &ToneCurve::new(2.2),
    )
    .unwrap();
    assert!(ColorProfile::from_icc(gray.icc().unwrap()).is_err());
    let lab = from_lab(&RgbSpace::Srgb.profile(), &[Lab::new(100.0, 0.0, 0.0)]);
    assert!(lab[0].iter().all(|v| (v - 1.0).abs() < 1e-3), "{lab:?}");
}
