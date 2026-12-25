//! The shader against a Rust copy of its maths, on an 8-bit sRGB surface.

use album_doc::Adjust;
use skia_safe::{
    AlphaType, ColorSpace, ColorType, Data, FilterMode, ImageInfo, MipmapMode, Rect,
    SamplingOptions, images, surfaces,
};

use super::{active, adjusted_paint};

/// The steps of `adjust.sksl`, on sRGB-encoded values 0..1.
fn reference(rgb: [f32; 3], a: &Adjust) -> [f32; 3] {
    let [exposure, contrast, warmth, saturation] = a.uniforms();
    let encode = |x: f32| {
        let v = x.abs();
        let e = if v <= 0.003_130_8 {
            12.92 * v
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        e.copysign(x)
    };
    let decode = |x: f32| {
        let v = x.abs();
        let d = if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        };
        d.copysign(x)
    };
    let curve = |x: f32| {
        if x <= 0.0 || x >= 1.0 {
            x
        } else {
            x + contrast * x * (1.0 - x) * (2.0 * x - 1.0)
        }
    };
    let (kr, kb) = ((0.35 * warmth).exp2(), (-0.35 * warmth).exp2());
    let keep = 0.2126 * kr + 0.7152 + 0.0722 * kb;
    let gains = [kr / keep, 1.0 / keep, kb / keep];
    let mut e = [0.0f32; 3];
    for i in 0..3 {
        let lin = decode(rgb[i]) * exposure.exp2() * gains[i];
        e[i] = curve(encode(lin));
    }
    let luma = 0.2126 * e[0] + 0.7152 * e[1] + 0.0722 * e[2];
    e.map(|v| encode(decode(luma + (v - luma) * (1.0 + saturation))))
}

const COLOURS: [[u8; 3]; 8] = [
    [20, 20, 20],
    [128, 128, 128],
    [235, 235, 235],
    [200, 60, 40],
    [40, 140, 70],
    [30, 70, 200],
    [240, 200, 150],
    [90, 60, 120],
];

/// Draws the colours through `adjust` on a surface in `space`, as 8-bit RGB.
fn draw(adjust: &Adjust, space: Option<ColorSpace>) -> Vec<[u8; 3]> {
    let n = COLOURS.len() as i32;
    let pixels: Vec<u8> = COLOURS
        .iter()
        .flat_map(|c| [c[0], c[1], c[2], 255])
        .collect();
    let srgb = ImageInfo::new(
        (n, 1),
        ColorType::RGBA8888,
        AlphaType::Premul,
        ColorSpace::new_srgb(),
    );
    let image = images::raster_from_data(&srgb, Data::new_copy(&pixels), n as usize * 4).unwrap();
    let info = ImageInfo::new((n, 1), ColorType::RGBA8888, AlphaType::Premul, space);
    let mut surface = surfaces::raster(&info, None, None).unwrap();
    let dst = Rect::from_wh(n as f32, 1.0);
    let sampling = SamplingOptions::new(FilterMode::Nearest, MipmapMode::None);
    let paint = adjusted_paint(&image, dst, sampling, adjust, 1.0).unwrap();
    surface.canvas().draw_rect(dst, &paint);
    let mut out = vec![0u8; n as usize * 4];
    assert!(surface.read_pixels(&info, &mut out, n as usize * 4, (0, 0)));
    out.chunks(4).map(|p| [p[0], p[1], p[2]]).collect()
}

fn cases() -> Vec<Adjust> {
    let base = Adjust::default();
    vec![
        Adjust {
            exposure: 1.0,
            ..base
        },
        Adjust {
            exposure: -1.0,
            ..base
        },
        Adjust {
            contrast: 50.0,
            ..base
        },
        Adjust {
            contrast: -50.0,
            ..base
        },
        Adjust {
            warmth: 50.0,
            ..base
        },
        Adjust {
            warmth: -50.0,
            ..base
        },
        Adjust {
            saturation: 50.0,
            ..base
        },
        Adjust {
            saturation: -50.0,
            ..base
        },
        Adjust { mono: true, ..base },
        Adjust {
            exposure: 0.4,
            contrast: 30.0,
            warmth: 25.0,
            saturation: -20.0,
            mono: false,
        },
    ]
}

#[test]
fn the_shader_follows_its_reference_maths() {
    for a in cases() {
        let got = draw(&a, Some(ColorSpace::new_srgb()));
        for (c, g) in COLOURS.iter().zip(&got) {
            let want = reference(c.map(|v| f32::from(v) / 255.0), &a);
            for i in 0..3 {
                let w = (want[i].clamp(0.0, 1.0) * 255.0).round();
                let d = (f32::from(g[i]) - w).abs();
                assert!(d <= 2.0, "{a:?} on {c:?}: got {g:?}, want {want:?}");
            }
        }
    }
}

#[test]
fn a_surface_without_a_colour_space_draws_as_srgb() {
    for a in cases() {
        assert_eq!(
            draw(&a, None),
            draw(&a, Some(ColorSpace::new_srgb())),
            "{a:?}"
        );
    }
}

#[test]
fn neutral_adjustments_draw_the_plain_way() {
    assert!(active(None).is_none());
    assert!(active(Some(&Adjust::default())).is_none());
    let warm = Adjust {
        warmth: 10.0,
        ..Adjust::default()
    };
    assert_eq!(active(Some(&warm)), Some(&warm));
}

#[test]
fn black_and_white_has_no_colour() {
    let got = draw(
        &Adjust {
            mono: true,
            ..Adjust::default()
        },
        Some(ColorSpace::new_srgb()),
    );
    for g in got {
        assert!(
            g[0].abs_diff(g[1]) <= 1 && g[1].abs_diff(g[2]) <= 1,
            "{g:?}"
        );
    }
}
