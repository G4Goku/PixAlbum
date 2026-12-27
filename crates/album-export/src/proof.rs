//! Soft-proofing: a picture as the lab's printer will print it, shown on an sRGB screen, with
//! the colours it cannot print marked.
//!
//! Two LittleCMS proofing transforms (sRGB → the lab's profile → sRGB): one with the gamut check,
//! run over every pixel (split across threads), whose out-of-gamut pixels come out as the alarm
//! colour; and the plain proof, run only on those, since a pixel whose true proof is the alarm
//! colour is not out of gamut.

use std::num::NonZeroUsize;
use std::thread;

use lcms2::{DisallowCache, Flags, PixelFormat, Profile, ThreadContext, Transform};

use crate::Error;
use crate::profiles::{ColorProfile, Intent, RgbSpace};

/// The marks' colour: a vivid magenta that photos rarely hold.
pub const MARK: [u8; 3] = [255, 0, 212];

/// A proofed picture: RGBA like the input, and the share of its pixels out of the gamut.
#[derive(Debug, Clone)]
pub struct Proof {
    pub rgba: Vec<u8>,
    /// 0 to 1.
    pub out_of_gamut: f64,
}

/// Proofs `rgba` (8-bit sRGB, alpha kept) through `profile`: [`Proofer::new`] then
/// [`Proofer::proof`].
pub fn soft_proof(
    rgba: &[u8],
    profile: &ColorProfile,
    intent: Intent,
    paper: bool,
    marks: bool,
) -> Result<Proof, Error> {
    Proofer::new(profile, intent, paper)?.proof(rgba, marks)
}

/// The two proofing transforms for one profile, intent and paper setting. Making them takes
/// longer than using them, so keep one while those stay the same.
pub struct Proofer {
    proof: Proofing,
    gamut: Proofing,
    // Last: the transforms use it until they are dropped.
    _context: ThreadContext,
}

impl Proofer {
    /// With `paper` the proof shows the paper's white and the ink's black (absolute
    /// colorimetric).
    pub fn new(profile: &ColorProfile, intent: Intent, paper: bool) -> Result<Self, Error> {
        let mut context = ThreadContext::new();
        let alarm = MARK.map(|c| u16::from(c) * 257);
        let mut codes = [0u16; 16];
        codes[..3].copy_from_slice(&alarm);
        context.set_alarm_codes(codes);
        let open = |icc: &[u8]| {
            Profile::new_icc_context(&context, icc)
                .map_err(|_| Error::Profile("not a readable ICC profile".into()))
        };
        let screen = open(RgbSpace::Srgb.icc())?;
        let lab = open(profile.icc())?;
        let to_lab = match intent {
            Intent::Relative => lcms2::Intent::RelativeColorimetric,
            Intent::Perceptual => lcms2::Intent::Perceptual,
        };
        let on_screen = if paper {
            lcms2::Intent::AbsoluteColorimetric
        } else {
            lcms2::Intent::RelativeColorimetric
        };
        let mut flags = Flags::NO_CACHE | Flags::SOFT_PROOFING | Flags::COPY_ALPHA;
        if !paper {
            flags = flags | Flags::BLACKPOINT_COMPENSATION;
        }
        let make = |flags: Flags<DisallowCache>| -> Result<Proofing, Error> {
            Transform::new_proofing_context(
                &context,
                &screen,
                PixelFormat::RGBA_8,
                &screen,
                PixelFormat::RGBA_8,
                &lab,
                to_lab,
                on_screen,
                flags,
            )
            .map_err(|_| Error::Profile(format!("cannot proof through {}", profile.description())))
        };
        let proof = make(flags)?;
        let gamut = make(flags | Flags::GAMUT_CHECK)?;
        Ok(Self {
            proof,
            gamut,
            _context: context,
        })
    }

    /// Proofs `rgba` (8-bit sRGB, alpha kept). With `marks` out-of-gamut pixels are painted in
    /// [`MARK`].
    pub fn proof(&self, rgba: &[u8], marks: bool) -> Result<Proof, Error> {
        if !rgba.len().is_multiple_of(4) {
            return Err(Error::Profile(
                "the picture is not whole RGBA pixels".into(),
            ));
        }
        let pixels: &[[u8; 4]] = whole_pixels(rgba);
        let mut proofed = vec![[0u8; 4]; pixels.len()];
        in_parallel(&self.gamut, pixels, &mut proofed);

        // The alarmed pixels, proofed plainly: out of gamut unless that gives the alarm colour too.
        let alarmed: Vec<usize> = (0..pixels.len())
            .filter(|&i| proofed[i][..3] == MARK)
            .collect();
        let source: Vec<[u8; 4]> = alarmed.iter().map(|&i| pixels[i]).collect();
        let mut plain = vec![[0u8; 4]; source.len()];
        self.proof.transform_pixels(&source, &mut plain);
        let mut out = 0usize;
        for (&i, p) in alarmed.iter().zip(&plain) {
            if p[..3] != MARK {
                out += 1;
                if !marks {
                    proofed[i] = *p;
                }
            }
        }
        let share = if pixels.is_empty() {
            0.0
        } else {
            out as f64 / pixels.len() as f64
        };
        Ok(Proof {
            rgba: proofed.into_iter().flatten().collect(),
            out_of_gamut: share,
        })
    }
}

type Proofing = Transform<[u8; 4], [u8; 4], ThreadContext, DisallowCache>;

/// Runs `transform` over `src` into `dst` in a few threads.
fn in_parallel(transform: &Proofing, src: &[[u8; 4]], dst: &mut [[u8; 4]]) {
    let threads = thread::available_parallelism()
        .map_or(1, NonZeroUsize::get)
        .min(8);
    let chunk = src.len().div_ceil(threads).max(1 << 14);
    thread::scope(|scope| {
        for (s, d) in src.chunks(chunk).zip(dst.chunks_mut(chunk)) {
            scope.spawn(move || transform.transform_pixels(s, d));
        }
    });
}

/// `rgba` as whole pixels (its length is a multiple of 4).
fn whole_pixels(rgba: &[u8]) -> &[[u8; 4]] {
    let (pixels, rest) = rgba.as_chunks::<4>();
    debug_assert!(rest.is_empty());
    pixels
}

#[cfg(test)]
#[path = "proof_tests.rs"]
mod tests;
