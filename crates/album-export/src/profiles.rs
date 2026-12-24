//! Colour profiles and conversions (LittleCMS).
//!
//! The built-in profiles are made here from their published primaries and tone curves, so no
//! third-party ICC file ships with the app. They are written as ICC v2.1, which every lab and
//! RIP reads.

use std::sync::OnceLock;

use lcms2::{
    CIExyY, CIExyYTRIPLE, ColorSpaceSignature, DisallowCache, Flags, GlobalContext, Locale, MLU,
    PixelFormat, Profile, Tag, TagSignature, ToneCurve, Transform,
};

use crate::Error;
use crate::lab::Lab;

/// An RGB space PixAlbum can export in without a lab's own profile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RgbSpace {
    Srgb,
    /// Adobe RGB (1998) primaries and gamma, under our own profile.
    AdobeRgb,
    DisplayP3,
}

const D65: (f64, f64) = (0.3127, 0.3290);

impl RgbSpace {
    pub const ALL: [RgbSpace; 3] = [RgbSpace::Srgb, RgbSpace::AdobeRgb, RgbSpace::DisplayP3];

    /// The profile description written into the files.
    pub fn description(self) -> &'static str {
        match self {
            RgbSpace::Srgb => "sRGB IEC61966-2.1",
            RgbSpace::AdobeRgb => "Compatible with Adobe RGB (1998)",
            RgbSpace::DisplayP3 => "Display P3",
        }
    }

    /// Red, green and blue chromaticities (x, y).
    fn primaries(self) -> [(f64, f64); 3] {
        match self {
            RgbSpace::Srgb => [(0.64, 0.33), (0.30, 0.60), (0.15, 0.06)],
            RgbSpace::AdobeRgb => [(0.64, 0.33), (0.21, 0.71), (0.15, 0.06)],
            RgbSpace::DisplayP3 => [(0.680, 0.320), (0.265, 0.690), (0.150, 0.060)],
        }
    }

    fn curve(self) -> ToneCurve {
        match self {
            // 563/256, as the Adobe RGB (1998) specification rounds 2.2.
            RgbSpace::AdobeRgb => ToneCurve::new(563.0 / 256.0),
            // The sRGB curve (IEC 61966-2-1), also used by Display P3.
            _ => ToneCurve::new_parametric(
                4,
                &[2.4, 1.0 / 1.055, 0.055 / 1.055, 1.0 / 12.92, 0.04045],
            )
            .expect("the sRGB curve is a valid parametric curve"),
        }
    }

    /// The ICC profile, made once.
    pub fn icc(self) -> &'static [u8] {
        static MADE: [OnceLock<Vec<u8>>; 3] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];
        MADE[self as usize].get_or_init(|| make_icc(self))
    }

    pub fn profile(self) -> ColorProfile {
        ColorProfile {
            icc: self.icc().to_vec(),
            description: self.description().to_owned(),
            builtin: Some(self),
        }
    }
}

fn make_icc(space: RgbSpace) -> Vec<u8> {
    let xy = |(x, y): (f64, f64)| CIExyY { x, y, Y: 1.0 };
    let [r, g, b] = space.primaries();
    let primaries = CIExyYTRIPLE {
        Red: xy(r),
        Green: xy(g),
        Blue: xy(b),
    };
    let curve = space.curve();
    let mut profile = Profile::new_rgb(&xy(D65), &primaries, &[&curve, &curve, &curve])
        .expect("published primaries make a valid profile");
    let mut desc = MLU::new(1);
    desc.set_text_ascii(space.description(), Locale::new("en_US"));
    profile.write_tag(TagSignature::ProfileDescriptionTag, Tag::MLU(&desc));
    let mut copyright = MLU::new(1);
    copyright.set_text_ascii("No copyright, use freely", Locale::new("en_US"));
    profile.write_tag(TagSignature::CopyrightTag, Tag::MLU(&copyright));
    profile.set_version(2.1);
    profile.icc().expect("a made profile serialises")
}

/// An output or source profile: one of ours, or an ICC file (a lab's, or one embedded in a photo).
#[derive(Clone, Debug)]
pub struct ColorProfile {
    icc: Vec<u8>,
    description: String,
    builtin: Option<RgbSpace>,
}

impl ColorProfile {
    /// Reads an ICC profile. Only RGB profiles are accepted for now (CMYK comes later).
    pub fn from_icc(icc: Vec<u8>) -> Result<Self, Error> {
        let profile = Profile::new_icc(&icc)
            .map_err(|_| Error::Profile("not a readable ICC profile".into()))?;
        if profile.color_space() != ColorSpaceSignature::RgbData {
            return Err(Error::Profile("only RGB profiles can be used".into()));
        }
        let description = profile
            .info(lcms2::InfoType::Description, Locale::new("en_US"))
            .filter(|d| !d.trim().is_empty())
            .unwrap_or_else(|| "ICC profile".into());
        let builtin = RgbSpace::ALL
            .into_iter()
            .find(|s| s.icc() == icc.as_slice());
        Ok(Self {
            icc,
            description,
            builtin,
        })
    }

    pub fn icc(&self) -> &[u8] {
        &self.icc
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    /// The built-in space this profile is, if it is one of ours.
    pub fn builtin(&self) -> Option<RgbSpace> {
        self.builtin
    }

    /// Whether converting between the two would change nothing.
    pub fn same_as(&self, other: &ColorProfile) -> bool {
        self.icc == other.icc
    }

    fn open(&self) -> Profile {
        Profile::new_icc(&self.icc).expect("checked when the profile was made")
    }
}

/// Rendering intent for the conversion to the output profile.
#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    serde::Serialize,
    serde::Deserialize,
    specta::Type,
)]
#[serde(rename_all = "camelCase")]
pub enum Intent {
    /// Relative colorimetric with black-point compensation: in-gamut colours stay exact.
    #[default]
    Relative,
    /// Perceptual: the whole image is compressed into the gamut (only lab profiles differ).
    Perceptual,
}

/// Pixel layouts a conversion reads or writes. Alpha, where there is one, passes through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pixels {
    Rgb8,
    Rgb16,
    Rgba8,
    Rgba16,
    /// Half floats, as Skia's F16 surfaces store them.
    RgbaF16,
    RgbaF32,
    RgbF64,
}

impl Pixels {
    fn format(self) -> PixelFormat {
        match self {
            Pixels::Rgb8 => PixelFormat::RGB_8,
            Pixels::Rgb16 => PixelFormat::RGB_16,
            Pixels::Rgba8 => PixelFormat::RGBA_8,
            Pixels::Rgba16 => PixelFormat::RGBA_16,
            Pixels::RgbaF16 => PixelFormat::RGBA_HALF_FLT,
            Pixels::RgbaF32 => PixelFormat::RGBA_FLT,
            Pixels::RgbF64 => PixelFormat::RGB_DBL,
        }
    }

    /// Bytes per pixel.
    pub fn size(self) -> usize {
        match self {
            Pixels::Rgb8 => 3,
            Pixels::Rgb16 => 6,
            Pixels::Rgba8 => 4,
            Pixels::Rgba16 | Pixels::RgbaF16 => 8,
            Pixels::RgbaF32 => 16,
            Pixels::RgbF64 => 24,
        }
    }

    fn has_alpha(self) -> bool {
        matches!(
            self,
            Pixels::Rgba8 | Pixels::Rgba16 | Pixels::RgbaF16 | Pixels::RgbaF32
        )
    }
}

/// A colour conversion between two profiles. It can be shared between threads.
pub struct Conversion {
    transform: Transform<u8, u8, GlobalContext, DisallowCache>,
    from: Pixels,
    to: Pixels,
}

impl Conversion {
    pub fn new(
        from: &ColorProfile,
        from_pixels: Pixels,
        to: &ColorProfile,
        to_pixels: Pixels,
        intent: Intent,
    ) -> Result<Self, Error> {
        let mut flags = Flags::NO_CACHE | Flags::BLACKPOINT_COMPENSATION;
        if from_pixels.has_alpha() && to_pixels.has_alpha() {
            flags = flags | Flags::COPY_ALPHA;
        }
        let intent = match intent {
            Intent::Relative => lcms2::Intent::RelativeColorimetric,
            Intent::Perceptual => lcms2::Intent::Perceptual,
        };
        let (src, dst) = (from.open(), to.open());
        let transform = Transform::new_flags_context(
            GlobalContext::new(),
            &src,
            from_pixels.format(),
            &dst,
            to_pixels.format(),
            intent,
            flags,
        )
        .map_err(|_| {
            Error::Profile(format!(
                "cannot convert from {} to {}",
                from.description, to.description
            ))
        })?;
        Ok(Self {
            transform,
            from: from_pixels,
            to: to_pixels,
        })
    }

    /// Converts whole pixels; `src` and `dst` must hold the same number of pixels.
    pub fn apply(&self, src: &[u8], dst: &mut [u8]) {
        assert_eq!(
            src.len() / self.from.size(),
            dst.len() / self.to.size(),
            "pixel counts differ"
        );
        self.transform.transform_pixels(src, dst);
    }

    /// Converts in place; only for conversions whose two layouts match.
    pub fn apply_in_place(&self, pixels: &mut [u8]) {
        assert_eq!(self.from, self.to, "in-place conversion needs one layout");
        self.transform.transform_in_place(pixels);
    }
}

/// Reads RGB values (0–1) in `profile` as D50 Lab, relative colorimetric: how the colour test
/// measures exported files.
pub fn to_lab(profile: &ColorProfile, rgb: &[[f64; 3]]) -> Vec<Lab> {
    let lab = Profile::new_lab4_context(
        GlobalContext::new(),
        &CIExyY {
            x: 0.3457,
            y: 0.3585,
            Y: 1.0,
        },
    )
    .expect("the Lab profile is built in");
    let t: Transform<[f64; 3], [f64; 3]> = Transform::new(
        &profile.open(),
        PixelFormat::RGB_DBL,
        &lab,
        PixelFormat::Lab_DBL,
        lcms2::Intent::RelativeColorimetric,
    )
    .expect("an RGB profile converts to Lab");
    let mut out = vec![[0.0; 3]; rgb.len()];
    t.transform_pixels(rgb, &mut out);
    out.into_iter().map(|[l, a, b]| Lab::new(l, a, b)).collect()
}

/// The inverse of [`to_lab`]: D50 Lab to RGB values (0–1) in `profile`, unclipped as far as the
/// profile allows.
pub fn from_lab(profile: &ColorProfile, lab: &[Lab]) -> Vec<[f64; 3]> {
    let lab_profile = Profile::new_lab4_context(
        GlobalContext::new(),
        &CIExyY {
            x: 0.3457,
            y: 0.3585,
            Y: 1.0,
        },
    )
    .expect("the Lab profile is built in");
    let t: Transform<[f64; 3], [f64; 3]> = Transform::new(
        &lab_profile,
        PixelFormat::Lab_DBL,
        &profile.open(),
        PixelFormat::RGB_DBL,
        lcms2::Intent::RelativeColorimetric,
    )
    .expect("Lab converts to an RGB profile");
    let src: Vec<[f64; 3]> = lab.iter().map(|c| [c.l, c.a, c.b]).collect();
    let mut out = vec![[0.0; 3]; lab.len()];
    t.transform_pixels(&src, &mut out);
    out
}

#[cfg(test)]
#[path = "profiles_tests.rs"]
mod tests;
