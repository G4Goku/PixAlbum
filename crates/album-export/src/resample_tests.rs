use album_doc::{Crop, Rect};
use fast_image_resize::images::{Image, ImageRef};
use fast_image_resize::{FilterType, PixelType, ResizeAlg, ResizeOptions, Resizer};
use image::metadata::Orientation;
use image::{DynamicImage, RgbImage};

use super::*;
use crate::layer::{Device, plan};
use crate::profiles::{Intent, Pixels, RgbSpace};

/// A smooth pattern with detail, so resampling differences would show.
fn pattern(w: u32, h: u32) -> Vec<u8> {
    let mut v = Vec::with_capacity((w * h * 3) as usize);
    for y in 0..h {
        for x in 0..w {
            v.push((x * 255 / w.max(1)) as u8);
            v.push((y * 255 / h.max(1)) as u8);
            v.push(((x * 7 + y * 13) % 256) as u8);
        }
    }
    v
}

/// Gradients only: no edges for Lanczos to ring on, so clipping cannot differ between orders.
fn smooth(w: u32, h: u32) -> Vec<u8> {
    let mut v = Vec::with_capacity((w * h * 3) as usize);
    for y in 0..h {
        for x in 0..w {
            v.extend([
                (x * 255 / w) as u8,
                (y * 255 / h) as u8,
                ((x + y) * 255 / (w + h)) as u8,
            ]);
        }
    }
    v
}

fn original(w: u32, h: u32, pixels: Vec<u8>) -> Original {
    Original {
        width: w,
        height: h,
        pixels: Buffer::U8(pixels),
        icc: None,
    }
}

fn lanczos(src: &[u8], w: u32, h: u32, crop: Area, ow: u32, oh: u32) -> Vec<u8> {
    let from = ImageRef::new(w, h, src, PixelType::U8x3).unwrap();
    let mut to = Image::new(ow, oh, PixelType::U8x3);
    let options = ResizeOptions::new()
        .resize_alg(ResizeAlg::Convolution(FilterType::Lanczos3))
        .crop(crop.x, crop.y, crop.w, crop.h);
    Resizer::new().resize(&from, &mut to, &options).unwrap();
    to.into_vec()
}

fn rgb_of(layer: &Layer) -> Vec<u8> {
    let Buffer::U8(v) = &layer.pixels else {
        panic!("8-bit layer expected")
    };
    assert!(v.chunks(4).all(|p| p[3] == 255), "opaque");
    v.chunks(4).flat_map(|p| [p[0], p[1], p[2]]).collect()
}

fn upright_image(stored: &[u8], w: u32, h: u32, o: u8) -> RgbImage {
    let mut img = DynamicImage::ImageRgb8(RgbImage::from_raw(w, h, stored.to_vec()).unwrap());
    img.apply_orientation(Orientation::from_exif(o).unwrap());
    img.into_rgb8()
}

#[test]
fn a_layer_is_one_lanczos_resample_of_the_original() {
    let (w, h) = (640, 427);
    let src = pattern(w, h);
    let d = Device {
        px_per_mm: 3.0,
        bleed_mm: 3.0,
        width: 2000,
        height: 1000,
    };
    let area = Rect {
        x: 5.3,
        y: 5.7,
        w: 100.0,
        h: 60.0,
    };
    let p = plan(
        &d,
        area,
        0.0,
        Crop {
            cx: 0.4,
            cy: 0.6,
            zoom: 1.3,
        },
        (w, h),
    )
    .unwrap();
    let layer = make_layer(&original(w, h, src.clone()), 1, &p, None).unwrap();
    assert_eq!((layer.width, layer.height), (p.width, p.height));
    assert_eq!(
        rgb_of(&layer),
        lanczos(&src, w, h, p.src, p.width, p.height),
        "bit for bit"
    );
}

#[test]
fn copies_turn_upright_like_the_image_crate() {
    let (w, h) = (7, 5);
    let stored: Vec<u8> = (0..w * h * 3).map(|i| (i * 5 % 256) as u8).collect();
    for o in 1..=8u8 {
        let up = upright_image(&stored, w, h, o);
        let (uw, uh) = up.dimensions();
        let part = LayerPlan {
            src: Area {
                x: 1.0,
                y: 1.0,
                w: 3.0,
                h: 2.0,
            },
            width: 3,
            height: 2,
            dst: Area {
                x: 0.0,
                y: 0.0,
                w: 1.0,
                h: 1.0,
            },
            exact: false,
            resample: false,
        };
        let layer = make_layer(&original(w, h, stored.clone()), o, &part, None).unwrap();
        let want: Vec<u8> = (1..3)
            .flat_map(|y| (1..4).map(move |x| (x, y)))
            .flat_map(|(x, y)| up.get_pixel(x, y).0)
            .collect();
        assert_eq!(rgb_of(&layer), want, "orientation {o}, part");

        // At scale 1 on whole pixels, the resampler copies too.
        let whole = LayerPlan {
            src: Area {
                x: 0.0,
                y: 0.0,
                w: f64::from(uw),
                h: f64::from(uh),
            },
            width: uw,
            height: uh,
            resample: true,
            ..part
        };
        let layer = make_layer(&original(w, h, stored.clone()), o, &whole, None).unwrap();
        assert_eq!(rgb_of(&layer), up.into_raw(), "orientation {o}, whole");
    }
}

#[test]
fn resampling_before_turning_upright_matches_after() {
    let (w, h) = (120, 80);
    let stored = smooth(w, h);
    for o in [3u8, 6, 7] {
        let up = upright_image(&stored, w, h, o);
        let (uw, uh) = up.dimensions();
        let src = Area {
            x: 10.5,
            y: 7.25,
            w: f64::from(uw) * 0.6,
            h: f64::from(uh) * 0.7,
        };
        let p = LayerPlan {
            src,
            width: 25,
            height: 35,
            dst: src,
            exact: true,
            resample: true,
        };
        let layer = make_layer(&original(w, h, stored.clone()), o, &p, None).unwrap();
        let want = lanczos(up.as_raw(), uw, uh, src, 25, 35);
        let worst = rgb_of(&layer)
            .iter()
            .zip(&want)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap();
        assert!(worst <= 1, "orientation {o}: off by {worst}");
    }
}

#[test]
fn sixteen_bit_originals_keep_their_detail() {
    let values: Vec<u16> = (0..4 * 3 * 3).map(|i| 1000 + i * 7).collect();
    let o = Original {
        width: 4,
        height: 3,
        pixels: Buffer::U16(values.clone()),
        icc: None,
    };
    let p = LayerPlan {
        src: Area {
            x: 0.0,
            y: 0.0,
            w: 4.0,
            h: 3.0,
        },
        width: 4,
        height: 3,
        dst: Area {
            x: 0.0,
            y: 0.0,
            w: 4.0,
            h: 3.0,
        },
        exact: true,
        resample: true,
    };
    let layer = make_layer(&o, 1, &p, None).unwrap();
    let Buffer::U16(out) = layer.pixels else {
        panic!()
    };
    let rgb: Vec<u16> = out.chunks(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    assert_eq!(rgb, values);
    assert!(out.chunks(4).all(|p| p[3] == u16::MAX));
}

#[test]
fn layers_convert_into_the_working_space() {
    let (w, h) = (64, 48);
    let src = pattern(w, h);
    let d = Device {
        px_per_mm: 2.0,
        bleed_mm: 0.0,
        width: 200,
        height: 200,
    };
    let p = plan(
        &d,
        Rect {
            x: 1.0,
            y: 1.0,
            w: 30.0,
            h: 20.0,
        },
        0.0,
        Crop::default(),
        (w, h),
    )
    .unwrap();
    let c = Conversion::new(
        &RgbSpace::AdobeRgb.profile(),
        Pixels::Rgba8,
        &RgbSpace::Srgb.profile(),
        Pixels::Rgba8,
        Intent::Relative,
    )
    .unwrap();
    let plain = make_layer(&original(w, h, src.clone()), 1, &p, None).unwrap();
    let converted = make_layer(&original(w, h, src), 1, &p, Some(&c)).unwrap();
    let mut want = plain.pixels.bytes().to_vec();
    c.apply_in_place(&mut want);
    assert_eq!(converted.pixels.bytes(), want.as_slice());
    assert_ne!(
        converted.pixels.bytes(),
        plain.pixels.bytes(),
        "Adobe RGB is not sRGB"
    );
}

#[test]
fn stored_rectangles_for_each_orientation() {
    let src = Area {
        x: 1.0,
        y: 2.0,
        w: 3.0,
        h: 4.0,
    };
    let (w, h) = (20.0, 10.0);
    assert_eq!(to_stored(src, 1, w, h), src);
    assert_eq!(
        to_stored(src, 3, w, h),
        Area {
            x: 16.0,
            y: 4.0,
            w: 3.0,
            h: 4.0
        }
    );
    assert_eq!(
        to_stored(src, 6, w, h),
        Area {
            x: 2.0,
            y: 6.0,
            w: 4.0,
            h: 3.0
        }
    );
    assert_eq!(
        to_stored(src, 8, w, h),
        Area {
            x: 14.0,
            y: 1.0,
            w: 4.0,
            h: 3.0
        }
    );
}
