use lcms2::{
    CIEXYZ, CIExyY, CIExyYTRIPLE, Profile, ProfileClassSignature, Tag, TagSignature, ToneCurve,
};

use super::*;

const GREEN: [u8; 4] = [0, 255, 0, 255];
const GREY: [u8; 4] = [128, 128, 128, 255];
const WHITE: [u8; 4] = [255, 255, 255, 255];

fn picture(pixels: &[[u8; 4]]) -> Vec<u8> {
    pixels.iter().flatten().copied().collect()
}

fn pixel(proof: &Proof, i: usize) -> [u8; 3] {
    let p = &proof.rgba[i * 4..i * 4 + 3];
    [p[0], p[1], p[2]]
}

/// An RGB printer profile with primaries well inside sRGB's, white at `white` (x, y).
fn narrow(white: (f64, f64), media: Option<CIEXYZ>) -> ColorProfile {
    let xy = |x, y| CIExyY { x, y, Y: 1.0 };
    let primaries = CIExyYTRIPLE {
        Red: xy(0.52, 0.34),
        Green: xy(0.34, 0.50),
        Blue: xy(0.20, 0.17),
    };
    let curve = ToneCurve::new(2.2);
    let mut p = Profile::new_rgb(&xy(white.0, white.1), &primaries, &[&curve, &curve, &curve])
        .expect("a valid profile");
    p.set_device_class(ProfileClassSignature::OutputClass);
    if let Some(m) = media {
        p.write_tag(TagSignature::MediaWhitePointTag, Tag::CIEXYZ(&m));
    }
    ColorProfile::from_icc(p.icc().expect("serialises")).expect("an RGB profile")
}

#[test]
fn an_srgb_proof_changes_almost_nothing_and_marks_nothing() {
    let rgba = picture(&[GREEN, GREY, WHITE, [200, 40, 90, 255]]);
    let proof = soft_proof(
        &rgba,
        &RgbSpace::Srgb.profile(),
        Intent::Relative,
        false,
        true,
    )
    .expect("proofs");
    assert_eq!(proof.out_of_gamut, 0.0);
    for (a, b) in proof.rgba.iter().zip(&rgba) {
        assert!(a.abs_diff(*b) <= 2, "{a} vs {b}");
    }
}

#[test]
fn colours_a_narrow_profile_cannot_print_are_marked_and_counted() {
    let lab = narrow((0.3457, 0.3585), None);
    let rgba = picture(&[GREEN, GREY, GREY, GREY]);
    let proof = soft_proof(&rgba, &lab, Intent::Relative, false, true).expect("proofs");
    assert_eq!(pixel(&proof, 0), MARK);
    assert_ne!(pixel(&proof, 1), MARK);
    assert!(
        (proof.out_of_gamut - 0.25).abs() < 1e-9,
        "{}",
        proof.out_of_gamut
    );

    let plain = soft_proof(&rgba, &lab, Intent::Relative, false, false).expect("proofs");
    assert_ne!(pixel(&plain, 0), MARK);
    assert!(plain.rgba.chunks(4).all(|p| p[..3] != MARK));
    // The green prints unlike the screen's, and the share is the same unmarked.
    let moved: u32 = pixel(&plain, 0)
        .iter()
        .zip(&GREEN)
        .map(|(a, b)| u32::from(a.abs_diff(*b)))
        .sum();
    assert!(moved > 40, "green proofs as {:?}", pixel(&plain, 0));
    assert_eq!(plain.out_of_gamut, proof.out_of_gamut);
    // Alpha passes through.
    assert!(plain.rgba.chunks(4).all(|p| p[3] == 255));
}

#[test]
fn simulating_the_paper_shows_its_white() {
    // A warm paper white, darker than the screen's.
    let media = CIEXYZ {
        X: 0.90,
        Y: 0.92,
        Z: 0.62,
    };
    let lab = narrow((0.3457, 0.3585), Some(media));
    let rgba = picture(&[WHITE]);
    let usual = soft_proof(&rgba, &lab, Intent::Relative, false, false).expect("proofs");
    let paper = soft_proof(&rgba, &lab, Intent::Relative, true, false).expect("proofs");
    assert!(
        pixel(&usual, 0).iter().all(|&c| c >= 253),
        "{:?}",
        pixel(&usual, 0)
    );
    let [r, g, b] = pixel(&paper, 0);
    assert!(g < 250 && b < r, "paper white {r} {g} {b}");
}

#[test]
fn one_proofer_proofs_many_pictures_alike() {
    let lab = narrow((0.3457, 0.3585), None);
    let proofer = Proofer::new(&lab, Intent::Perceptual, false).expect("made");
    let a = picture(&[GREEN, GREY]);
    let b = picture(&[GREY, GREEN, WHITE]);
    for rgba in [&a, &b, &a] {
        let kept = proofer.proof(rgba, true).expect("proofs");
        let fresh = soft_proof(rgba, &lab, Intent::Perceptual, false, true).expect("proofs");
        assert_eq!(kept.rgba, fresh.rgba);
        assert_eq!(kept.out_of_gamut, fresh.out_of_gamut);
    }
}

#[test]
fn a_broken_picture_is_refused() {
    assert!(
        soft_proof(
            &[1, 2, 3],
            &RgbSpace::Srgb.profile(),
            Intent::Relative,
            false,
            true
        )
        .is_err()
    );
}
