//! From composited bands to the output picture: the one conversion to the output profile, then
//! pages split at the fold.

use album_doc::Album;
use album_render::{Fonts, Images};

use crate::Error;
use crate::compose::{Band, Readout, Working, bands, device, render_band};
use crate::encode::Picture;
use crate::profiles::{ColorProfile, Conversion, Intent, Pixels};
use crate::source::{Buffer, Depth};

/// Where the pixels end up: the output profile and depth, and how bands get there.
pub struct Target {
    pub working: Working,
    pub output: ColorProfile,
    pub depth: Depth,
    readout: Readout,
    /// Working → output, when they differ (a lab's profile).
    conversion: Option<Conversion>,
}

impl Target {
    pub fn new(output: &ColorProfile, depth: Depth, intent: Intent) -> Result<Self, Error> {
        let working = Working::for_output(output);
        let px = match depth {
            Depth::Eight => Pixels::Rgb8,
            Depth::Sixteen => Pixels::Rgb16,
        };
        let (readout, conversion) = if working.profile.same_as(output) {
            (
                if depth == Depth::Eight {
                    Readout::Rgba8
                } else {
                    Readout::Rgba16
                },
                None,
            )
        } else {
            let c = Conversion::new(&working.profile, Pixels::RgbaF16, output, px, intent)?;
            (Readout::RgbaF16, Some(c))
        };
        Ok(Self {
            working,
            output: output.clone(),
            depth,
            readout,
            conversion,
        })
    }

    /// Adds a band's pixels to `out` as RGB in the output space.
    fn append(&self, band: &Band, out: &mut Buffer) {
        match (&self.conversion, out) {
            (Some(c), Buffer::U8(v)) => {
                let start = v.len();
                v.resize(start + band.pixels.len() / 8 * 3, 0);
                c.apply(&band.pixels, &mut v[start..]);
            }
            (Some(c), Buffer::U16(v)) => {
                let start = v.len();
                v.resize(start + band.pixels.len() / 8 * 3, 0);
                c.apply(&band.pixels, bytemuck::cast_slice_mut(&mut v[start..]));
            }
            (None, Buffer::U8(v)) => {
                v.extend(
                    band.pixels
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .flat_map(|p| [p[0], p[1], p[2]]),
                );
            }
            (None, Buffer::U16(v)) => {
                let px: &[u16] = &bytemuck::pod_collect_to_vec(&band.pixels);
                v.extend(
                    px.as_chunks::<4>()
                        .0
                        .iter()
                        .flat_map(|p| [p[0], p[1], p[2]]),
                );
            }
        }
    }
}

/// Renders spread `index` at `px_per_mm` into the output space, band by band, each band's
/// surface within `band_bytes`.
pub fn render_picture(
    album: &Album,
    index: usize,
    px_per_mm: f32,
    layers: &dyn Images,
    fonts: &Fonts,
    target: &Target,
    band_bytes: usize,
) -> Result<Picture, Error> {
    let d = device(album, px_per_mm);
    let count = d.width as usize * d.height as usize * 3;
    let mut pixels = match target.depth {
        Depth::Eight => Buffer::U8(Vec::with_capacity(count)),
        Depth::Sixteen => Buffer::U16(Vec::with_capacity(count)),
    };
    for rows in bands(d.width, d.height, band_bytes) {
        let band = render_band(
            album,
            index,
            px_per_mm,
            layers,
            fonts,
            &target.working,
            rows,
            target.readout,
        )?;
        target.append(&band, &mut pixels);
    }
    Ok(Picture {
        width: d.width,
        height: d.height,
        pixels,
    })
}

/// The spread's pages: split at the fold for two-page spreads, with no bleed at the fold; one
/// page otherwise.
pub fn pages(picture: Picture, album: &Album, px_per_mm: f32) -> Vec<Picture> {
    let Some(page_w) = album.preset.fold_x() else {
        return vec![picture];
    };
    let fold = ((page_w + album.preset.bleed_mm) * f64::from(px_per_mm)).round() as u32;
    split(&picture, fold)
}

/// Two pages `fold` pixels wide each. Rounding can leave the spread a pixel short of two pages
/// or one past them: the right page then repeats or drops its outermost column, in the bleed.
fn split(picture: &Picture, fold: u32) -> Vec<Picture> {
    let fold = fold.clamp(1, picture.width.max(1));
    vec![columns(picture, 0, fold), columns(picture, fold, 2 * fold)]
}

/// Columns `from..to` of the picture; columns past its right edge repeat the last one.
fn columns(picture: &Picture, from: u32, to: u32) -> Picture {
    fn rows<T: Copy>(v: &[T], picture: &Picture, from: u32, to: u32) -> Vec<T> {
        let stride = picture.width as usize * 3;
        let inside = to.min(picture.width).saturating_sub(from) as usize;
        let past = (to - from) as usize - inside;
        let start = from as usize * 3;
        let mut out = Vec::with_capacity((to - from) as usize * 3 * picture.height as usize);
        for row in v.chunks_exact(stride) {
            out.extend_from_slice(&row[start..start + inside * 3]);
            for _ in 0..past {
                out.extend_from_slice(&row[stride - 3..]);
            }
        }
        out
    }
    let pixels = match &picture.pixels {
        Buffer::U8(v) => Buffer::U8(rows(v, picture, from, to)),
        Buffer::U16(v) => Buffer::U16(rows(v, picture, from, to)),
    };
    Picture {
        width: to - from,
        height: picture.height,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::RgbSpace;

    #[test]
    fn built_in_outputs_need_no_last_conversion() {
        for space in RgbSpace::ALL {
            let t = Target::new(&space.profile(), Depth::Sixteen, Intent::Relative).unwrap();
            assert!(
                t.conversion.is_none() && t.readout == Readout::Rgba16,
                "{space:?}"
            );
        }
        // A profile that is not one of ours: composite in Adobe RGB, convert at the end.
        let lab = ColorProfile::from_icc(lcms2::Profile::new_srgb().icc().unwrap()).unwrap();
        let t = Target::new(&lab, Depth::Eight, Intent::Perceptual).unwrap();
        assert_eq!(t.working.profile.builtin(), Some(RgbSpace::AdobeRgb));
        assert!(t.conversion.is_some() && t.readout == Readout::RgbaF16);
    }

    #[test]
    fn bands_become_rgb() {
        let t = Target::new(&RgbSpace::Srgb.profile(), Depth::Eight, Intent::Relative).unwrap();
        let band = Band {
            top: 0,
            rows: 1,
            pixels: vec![1, 2, 3, 255, 4, 5, 6, 255],
        };
        let mut out = Buffer::U8(Vec::new());
        t.append(&band, &mut out);
        assert_eq!(out, Buffer::U8(vec![1, 2, 3, 4, 5, 6]));

        // Half floats 1.0, 0.5, 0.0 through a lab profile (Little CMS's sRGB) to 16 bits.
        let lab = ColorProfile::from_icc(lcms2::Profile::new_srgb().icc().unwrap()).unwrap();
        let t = Target::new(&lab, Depth::Sixteen, Intent::Relative).unwrap();
        let half: Vec<u8> = [0x3C00u16, 0x3C00, 0x3C00, 0x3C00]
            .iter()
            .flat_map(|v| v.to_ne_bytes())
            .collect();
        let mut out = Buffer::U16(Vec::new());
        t.append(
            &Band {
                top: 0,
                rows: 1,
                pixels: half,
            },
            &mut out,
        );
        let Buffer::U16(v) = out else { unreachable!() };
        assert!(v.iter().all(|&c| c >= 65530), "white stays white: {v:?}");
    }

    #[test]
    fn pages_are_the_same_width() {
        // One row; each pixel's red value is its column.
        let row = |w: u8| Picture {
            width: u32::from(w),
            height: 1,
            pixels: Buffer::U8((0..w).flat_map(|x| [x, 0, 0]).collect()),
        };
        let red = |p: &Picture| match &p.pixels {
            Buffer::U8(v) => v.iter().step_by(3).copied().collect::<Vec<u8>>(),
            Buffer::U16(_) => unreachable!(),
        };
        // Even: an exact split.
        let p = split(&row(6), 3);
        assert_eq!((red(&p[0]), red(&p[1])), (vec![0, 1, 2], vec![3, 4, 5]));
        // A pixel short: the right page repeats its outer column.
        let p = split(&row(5), 3);
        assert_eq!((red(&p[0]), red(&p[1])), (vec![0, 1, 2], vec![3, 4, 4]));
        // A pixel past two pages: the outer column is dropped.
        let p = split(&row(7), 3);
        assert_eq!((red(&p[0]), red(&p[1])), (vec![0, 1, 2], vec![3, 4, 5]));
        assert!(p.iter().all(|p| p.width == 3));
    }
}
