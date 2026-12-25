//! The shader against a Rust copy of its maths, on an 8-bit sRGB surface.

use album_doc::{Adjust, Lut, builtin_looks, builtin_lut};
use skia_safe::{
    AlphaType, ColorSpace, ColorType, Data, FilterMode, ImageInfo, MipmapMode, Rect,
    SamplingOptions, images, surfaces,
};

use super::{Grade, active, adjusted_paint};

/// The look: trilinear between the eight entries around `e`, as the shader reads them.
fn trilinear(lut: &Lut, e: [f32; 3]) -> [f32; 3] {
    let top = (lut.size - 1) as f32;
    let p = e.map(|v| v.clamp(0.0, 1.0) * top);
    let i = p.map(|v| v.floor().min(top - 1.0));
    let f = [p[0] - i[0], p[1] - i[1], p[2] - i[2]];
    let i = i.map(|v| v as usize);
    let mix = |a: [f32; 3], b: [f32; 3], t: f32| [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t);
    let at = |dr, dg, db| lut.at(i[0] + dr, i[1] + dg, i[2] + db);
    let c00 = mix(at(0, 0, 0), at(1, 0, 0), f[0]);
    let c10 = mix(at(0, 1, 0), at(1, 1, 0), f[0]);
    let c01 = mix(at(0, 0, 1), at(1, 0, 1), f[0]);
    let c11 = mix(at(0, 1, 1), at(1, 1, 1), f[0]);
    mix(mix(c00, c10, f[1]), mix(c01, c11, f[1]), f[2])
}

/// The steps of `adjust.sksl`, on sRGB-encoded values 0..1.
fn reference(rgb: [f32; 3], a: &Adjust, lut: Option<&Lut>) -> [f32; 3] {
    let [exposure, contrast, warmth, saturation, amount] = a.uniforms();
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
    let (kr, kb) = ((0.5 * warmth).exp2(), (-0.5 * warmth).exp2());
    let keep = 0.2126 * kr + 0.7152 + 0.0722 * kb;
    let gains = [kr / keep, 1.0 / keep, kb / keep];
    let mut e = [0.0f32; 3];
    for i in 0..3 {
        e[i] = encode(decode(rgb[i]) * exposure.exp2() * gains[i]);
    }
    if let Some(lut) = lut.filter(|_| amount > 0.0) {
        let l = trilinear(lut, e);
        e = [0, 1, 2].map(|k| e[k] + (l[k] - e[k]) * amount);
    }
    let e = e.map(curve);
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

/// Draws the colours through `adjust` and `lut` on a surface in `space`, as 8-bit RGB.
fn draw_with(adjust: &Adjust, lut: Option<&Lut>, space: Option<ColorSpace>) -> Vec<[u8; 3]> {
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
    let grade = Grade::of(Some(adjust), lut).unwrap();
    let paint = adjusted_paint(&image, dst, sampling, grade, 1.0).unwrap();
    surface.canvas().draw_rect(dst, &paint);
    let mut out = vec![0u8; n as usize * 4];
    assert!(surface.read_pixels(&info, &mut out, n as usize * 4, (0, 0)));
    out.chunks(4).map(|p| [p[0], p[1], p[2]]).collect()
}

fn draw(adjust: &Adjust, space: Option<ColorSpace>) -> Vec<[u8; 3]> {
    draw_with(adjust, None, space)
}

/// Checks a drawing against the reference, within 2 levels of 255.
fn follows(a: &Adjust, lut: Option<&Lut>) {
    let got = draw_with(a, lut, Some(ColorSpace::new_srgb()));
    for (c, g) in COLOURS.iter().zip(&got) {
        let want = reference(c.map(|v| f32::from(v) / 255.0), a, lut);
        for i in 0..3 {
            let w = (want[i].clamp(0.0, 1.0) * 255.0).round();
            let d = (f32::from(g[i]) - w).abs();
            assert!(d <= 2.0, "{a:?} on {c:?}: got {g:?}, want {want:?}");
        }
    }
}

fn cases() -> Vec<Adjust> {
    let base = Adjust::default();
    vec![
        Adjust {
            exposure: 1.0,
            ..base.clone()
        },
        Adjust {
            exposure: -1.0,
            ..base.clone()
        },
        Adjust {
            contrast: 50.0,
            ..base.clone()
        },
        Adjust {
            contrast: -50.0,
            ..base.clone()
        },
        Adjust {
            warmth: 50.0,
            ..base.clone()
        },
        Adjust {
            warmth: -50.0,
            ..base.clone()
        },
        Adjust {
            saturation: 50.0,
            ..base.clone()
        },
        Adjust {
            saturation: -50.0,
            ..base.clone()
        },
        Adjust {
            mono: true,
            ..base.clone()
        },
        Adjust {
            exposure: 0.4,
            contrast: 30.0,
            warmth: 25.0,
            saturation: -20.0,
            ..base.clone()
        },
    ]
}

#[test]
fn the_shader_follows_its_reference_maths() {
    for a in cases() {
        follows(&a, None);
    }
}

fn with_look(id: &str, amount: f64) -> Adjust {
    Adjust {
        look: Some(id.into()),
        look_amount: amount,
        ..Adjust::default()
    }
}

#[test]
fn looks_follow_their_reference() {
    for info in builtin_looks() {
        let lut = builtin_lut(&info.id).unwrap();
        follows(&with_look(&info.id, 100.0), Some(&lut));
        follows(&with_look(&info.id, 50.0), Some(&lut));
        let mixed = Adjust {
            exposure: 0.3,
            contrast: 20.0,
            warmth: -30.0,
            ..with_look(&info.id, 70.0)
        };
        follows(&mixed, Some(&lut));
    }
}

#[test]
fn an_identity_look_changes_nothing() {
    let n = 5;
    let mut rgb = Vec::new();
    for b in 0..n {
        for g in 0..n {
            for r in 0..n {
                rgb.extend([r, g, b].map(|v| v as f32 / (n - 1) as f32));
            }
        }
    }
    let identity = Lut { size: n, rgb };
    let warm = Adjust {
        warmth: 30.0,
        ..Adjust::default()
    };
    let looked = Adjust {
        look: Some("same".into()),
        ..warm.clone()
    };
    let srgb = Some(ColorSpace::new_srgb());
    let plain = draw(&warm, srgb.clone());
    for (a, b) in plain.iter().zip(draw_with(&looked, Some(&identity), srgb)) {
        for i in 0..3 {
            assert!(a[i].abs_diff(b[i]) <= 1, "{a:?} against {b:?}");
        }
    }
}

#[test]
fn a_look_that_is_not_known_draws_without_it() {
    let srgb = Some(ColorSpace::new_srgb());
    let warm = Adjust {
        warmth: 30.0,
        ..Adjust::default()
    };
    let lost = Adjust {
        look: Some("gone".into()),
        ..warm.clone()
    };
    assert_eq!(draw(&lost, srgb.clone()), draw(&warm, srgb));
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
    let mono = Adjust {
        mono: true,
        ..Adjust::default()
    };
    let lut = builtin_lut("golden-hour").unwrap();
    let toned = Adjust {
        mono: true,
        ..with_look("golden-hour", 100.0)
    };
    let srgb = Some(ColorSpace::new_srgb());
    let got = draw(&mono, srgb.clone())
        .into_iter()
        .chain(draw_with(&toned, Some(&lut), srgb));
    for g in got {
        assert!(
            g[0].abs_diff(g[1]) <= 1 && g[1].abs_diff(g[2]) <= 1,
            "{g:?}"
        );
    }
}
