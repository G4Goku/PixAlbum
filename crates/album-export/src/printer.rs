//! The output intent's profile for PDF/X: an output-device (`prtr`) ICC profile.
//!
//! A lab's own profile usually is one already. Our built-in spaces are display (`mntr`) matrix
//! profiles, which PDF/X does not take as an output intent, so the same colours are written
//! again as a v4 printer profile: its AToB and BToA tables come from LittleCMS device links of
//! the display profile to and from Lab, and its gamut tag holds every colour (an RGB space
//! prints all of its own colours).

use lcms2::{
    CIEXYZ, ColorSpaceSignature, Flags, Intent, Locale, MLU, PixelFormat, Profile,
    ProfileClassSignature, Tag, TagSignature, Transform,
};

use crate::Error;
use crate::profiles::ColorProfile;

/// D50, the PCS white.
const D50: CIEXYZ = CIEXYZ {
    X: 0.9642,
    Y: 1.0,
    Z: 0.8249,
};

/// `profile` as an output-device profile with the same colours: itself when it is one.
pub fn printer_icc(profile: &ColorProfile) -> Result<Vec<u8>, Error> {
    let bad = |what: &str| Error::Profile(format!("could not make the output intent: {what}"));
    let display = Profile::new_icc(profile.icc()).map_err(|_| bad("the profile does not read"))?;
    if display.device_class() == ProfileClassSignature::OutputClass {
        return Ok(profile.icc().to_vec());
    }
    let lab = Profile::new_lab4_context(lcms2::GlobalContext::new(), &D50_XYY)
        .map_err(|_| bad("no Lab profile"))?;
    let flags = Flags::HIGHRES_PRECALC | Flags::NO_WHITE_ON_WHITE_FIXUP;
    let to_lab: Transform<[u16; 3], [u16; 3]> = Transform::new_flags(
        &display,
        PixelFormat::RGB_16,
        &lab,
        PixelFormat::Lab_16,
        Intent::RelativeColorimetric,
        flags,
    )
    .map_err(|_| bad("RGB to Lab"))?;
    let from_lab: Transform<[u16; 3], [u16; 3]> = Transform::new_flags(
        &lab,
        PixelFormat::Lab_16,
        &display,
        PixelFormat::RGB_16,
        Intent::RelativeColorimetric,
        flags,
    )
    .map_err(|_| bad("Lab to RGB"))?;
    // Saved and read again, so each table is in the form an ICC file holds.
    let link = |t: &Transform<[u16; 3], [u16; 3]>| {
        Profile::new_device_link(t, 4.3, Flags::default())
            .and_then(|p| p.icc())
            .and_then(|icc| Profile::new_icc(&icc))
            .map_err(|_| bad("device link"))
    };
    let mut out = link(&to_lab)?;
    let back = link(&from_lab)?;
    let Tag::Pipeline(b2a) = back.read_tag(TagSignature::AToB0Tag) else {
        return Err(bad("no Lab to RGB table"));
    };
    out.set_device_class(ProfileClassSignature::OutputClass);
    out.set_color_space(ColorSpaceSignature::RgbData);
    out.set_pcs(ColorSpaceSignature::LabData);
    out.set_header_rendering_intent(Intent::RelativeColorimetric);
    let _ = out.remove_tag(TagSignature::ProfileSequenceDescTag);
    let _ = out.remove_tag(TagSignature::ProfileSequenceIdTag);
    let written = out.write_tag(TagSignature::BToA0Tag, Tag::Pipeline(b2a))
        && out.link_tag(TagSignature::AToB1Tag, TagSignature::AToB0Tag)
        && out.link_tag(TagSignature::AToB2Tag, TagSignature::AToB0Tag)
        && out.link_tag(TagSignature::BToA1Tag, TagSignature::BToA0Tag)
        && out.link_tag(TagSignature::BToA2Tag, TagSignature::BToA0Tag)
        && out.write_tag(TagSignature::MediaWhitePointTag, Tag::CIEXYZ(&D50));
    let mut desc = MLU::new(1);
    desc.set_text_ascii(profile.description(), Locale::new("en_US"));
    let mut copyright = MLU::new(1);
    copyright.set_text_ascii("No copyright, use freely", Locale::new("en_US"));
    if !(written
        && out.write_tag(TagSignature::ProfileDescriptionTag, Tag::MLU(&desc))
        && out.write_tag(TagSignature::CopyrightTag, Tag::MLU(&copyright)))
    {
        return Err(bad("the tables do not write"));
    }
    let icc = out.icc().map_err(|_| bad("the profile does not save"))?;
    Ok(with_gamut_tag(icc))
}

const D50_XYY: lcms2::CIExyY = lcms2::CIExyY {
    x: 0.3457,
    y: 0.3585,
    Y: 1.0,
};

/// Adds a `gamt` tag that holds every colour: a lut8 table from Lab to one channel, all 0
/// (in gamut). LittleCMS cannot build that table through this crate, so it is written here.
fn with_gamut_tag(icc: Vec<u8>) -> Vec<u8> {
    let be32 = |b: &[u8], at: usize| u32::from_be_bytes(b[at..at + 4].try_into().expect("4"));
    let count = be32(&icc, 128) as usize;
    let table_end = 132 + 12 * count;
    let mut data = Vec::new();
    data.extend_from_slice(b"mft1\0\0\0\0");
    data.extend_from_slice(&[3, 1, 2, 0]);
    for v in [1, 0, 0, 0, 1, 0, 0, 0, 1] {
        data.extend_from_slice(&(v * 0x1_0000_i32).to_be_bytes());
    }
    for _ in 0..3 {
        data.extend((0..=255).map(|v: u32| v as u8));
    }
    data.extend_from_slice(&[0; 8]);
    data.extend((0..=255).map(|v: u32| v as u8));
    let mut out = Vec::with_capacity(icc.len() + 12 + data.len() + 3);
    out.extend_from_slice(&icc[..128]);
    out.extend_from_slice(&((count + 1) as u32).to_be_bytes());
    for n in 0..count {
        let at = 132 + 12 * n;
        out.extend_from_slice(&icc[at..at + 4]);
        out.extend_from_slice(&(be32(&icc, at + 4) + 12).to_be_bytes());
        out.extend_from_slice(&icc[at + 8..at + 12]);
    }
    let mut body = icc[table_end..].to_vec();
    while !body.len().is_multiple_of(4) {
        body.push(0);
    }
    let gamut_at = (out.len() + 12 + body.len()) as u32;
    out.extend_from_slice(b"gamt");
    out.extend_from_slice(&gamut_at.to_be_bytes());
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(&body);
    out.extend_from_slice(&data);
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
    let size = out.len() as u32;
    out[0..4].copy_from_slice(&size.to_be_bytes());
    // The profile ID (an MD5 of the profile) no longer matches: zero means "not computed".
    out[84..100].fill(0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab::delta_e00;
    use crate::profiles::{RgbSpace, from_lab, to_lab};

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
    fn built_in_spaces_become_printer_profiles_with_the_same_colours() {
        for space in [RgbSpace::Srgb, RgbSpace::AdobeRgb, RgbSpace::DisplayP3] {
            let display = space.profile();
            let icc = printer_icc(&display).unwrap();
            let p = Profile::new_icc(&icc).unwrap();
            assert_eq!(p.device_class(), ProfileClassSignature::OutputClass);
            assert_eq!(p.color_space(), ColorSpaceSignature::RgbData);
            assert_eq!(p.pcs(), ColorSpaceSignature::LabData);
            for tag in [
                TagSignature::AToB0Tag,
                TagSignature::BToA0Tag,
                TagSignature::AToB1Tag,
                TagSignature::BToA2Tag,
                TagSignature::GamutTag,
                TagSignature::MediaWhitePointTag,
                TagSignature::ProfileDescriptionTag,
                TagSignature::CopyrightTag,
            ] {
                assert!(p.has_tag(tag), "{space:?}: {tag:?}");
            }
            assert!(matches!(
                p.read_tag(TagSignature::GamutTag),
                Tag::Pipeline(_)
            ));
            let printer = ColorProfile::from_icc(icc).unwrap();
            assert_eq!(printer.description(), display.description());
            let rgb = grid();
            let (a, b) = (to_lab(&display, &rgb), to_lab(&printer, &rgb));
            let worst = a
                .iter()
                .zip(&b)
                .map(|(&x, &y)| delta_e00(x, y))
                .fold(0.0, f64::max);
            assert!(worst < 1.0, "{space:?}: to Lab ΔE00 {worst:.3}");
            // Back from Lab through the printer profile, measured as the display profile sees it.
            let back = to_lab(&display, &from_lab(&printer, &a));
            let worst = a
                .iter()
                .zip(&back)
                .map(|(&x, &y)| delta_e00(x, y))
                .fold(0.0, f64::max);
            let mean = a
                .iter()
                .zip(&back)
                .map(|(&x, &y)| delta_e00(x, y))
                .sum::<f64>()
                / a.len() as f64;
            // A sampled inverse table: PDF pages are drawn in the intent's own colours (DeviceRGB),
            // so it only serves content that would need converting.
            assert!(
                mean < 0.5 && worst < 2.0,
                "{space:?}: from Lab ΔE00 mean {mean:.3}, worst {worst:.3}"
            );
        }
    }

    #[test]
    fn a_printer_profile_is_kept_as_it_is() {
        let once = printer_icc(&RgbSpace::AdobeRgb.profile()).unwrap();
        let twice = printer_icc(&ColorProfile::from_icc(once.clone()).unwrap()).unwrap();
        assert_eq!(once, twice);
    }
}
