//! The colour target: a chart of known Lab colours, in a 16-bit Adobe RGB original, exported in
//! every output profile and format, read back through each file's own profile. Every patch
//! must land within ΔE00 1 of its colour.

mod support;

use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use album_doc::{Album, Background, Element, PhotoFrame, PhotoRef, Rect};
use album_export::compose::device;
use album_export::encode::{Format, Picture, TiffCompression, encode};
use album_export::lab::{Lab, delta_e00};
use album_export::output::{Target, render_picture};
use album_export::profiles::{ColorProfile, Intent, RgbSpace, from_lab, to_lab};
use album_export::source::{Buffer, Depth, decode};
use album_export::spread::{Conversions, spread_layers};
use support::{Files, album, fonts};

const COLS: usize = 6;
const ROWS: usize = 4;
const PX_PER_MM: f32 = 3.0;

/// 24 colours inside sRGB, so every output space holds them: a grey ramp, twelve hues and six
/// skin, foliage and sky tones.
fn colours() -> Vec<Lab> {
    let mut srgb: Vec<[f64; 3]> = [0.04, 0.2, 0.4, 0.6, 0.8, 0.96]
        .iter()
        .map(|&v| [v, v, v])
        .collect();
    for i in 0..12 {
        srgb.push(hsv(f64::from(i) * 30.0, 0.65, 0.85));
    }
    srgb.extend([
        [0.45, 0.32, 0.26],
        [0.76, 0.59, 0.51],
        [0.36, 0.48, 0.61],
        [0.34, 0.42, 0.26],
        [0.51, 0.5, 0.69],
        [0.39, 0.74, 0.67],
    ]);
    to_lab(&RgbSpace::Srgb.profile(), &srgb)
}

fn hsv(h: f64, s: f64, v: f64) -> [f64; 3] {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [r + v - c, g + v - c, b + v - c]
}

/// Writes the chart as a 16-bit PNG tagged Adobe RGB, `width` wide and the bleed box's shape.
fn write_chart(path: &Path, album: &Album, lab: &[Lab], width: u32) {
    let (w, h) = (
        album.preset.spread().w + 2.0 * album.preset.bleed_mm,
        album.preset.spread().h + 2.0 * album.preset.bleed_mm,
    );
    let height = (f64::from(width) * h / w).round() as u32;
    let rgb = from_lab(&RgbSpace::AdobeRgb.profile(), lab);
    let mut px = Vec::with_capacity(width as usize * height as usize * 3);
    for y in 0..height {
        for x in 0..width {
            let (c, r) = (
                x as usize * COLS / width as usize,
                y as usize * ROWS / height as usize,
            );
            px.extend(rgb[r * COLS + c].map(|v| (v.clamp(0.0, 1.0) * 65535.0).round() as u16));
        }
    }
    let chart = Picture {
        width,
        height,
        pixels: Buffer::U16(px),
    };
    let out = BufWriter::new(File::create(path).unwrap());
    encode(&chart, Format::Png, RgbSpace::AdobeRgb.icc(), 300, out).unwrap();
}

/// The parity album cut down to one spread: the chart filling the bleed box.
fn chart_album() -> Album {
    let mut album = album();
    album.spreads.truncate(1);
    let (bleed, trim) = (album.preset.bleed_mm, album.preset.spread());
    let mut frame = PhotoFrame::new(
        1,
        Rect {
            x: -bleed,
            y: -bleed,
            w: trim.w + 2.0 * bleed,
            h: trim.h + 2.0 * bleed,
        },
    );
    frame.photo = Some(PhotoRef {
        id: 1,
        fp: String::new(),
    });
    let spread = &mut album.spreads[0];
    spread.background = Background::Color {
        color: "#ffffff".into(),
    };
    spread.elements = vec![Element::Photo(frame)];
    album
}

/// Exports the chart spread to `path`.
fn export(album: &Album, chart: &Path, output: &ColorProfile, format: Format, path: &Path) {
    let depth = if format.holds_16_bits() {
        Depth::Sixteen
    } else {
        Depth::Eight
    };
    let target = Target::new(output, depth, Intent::Relative).unwrap();
    let sources = Files(vec![(1, chart.to_path_buf())]);
    let d = device(album, PX_PER_MM);
    let layers = spread_layers(
        album,
        0,
        &d,
        &sources,
        &target.working,
        depth,
        &Conversions::default(),
    )
    .unwrap();
    let picture = render_picture(album, 0, PX_PER_MM, &layers, &fonts(), &target, 1 << 20).unwrap();
    encode(
        &picture,
        format,
        output.icc(),
        300,
        BufWriter::new(File::create(path).unwrap()),
    )
    .unwrap();
}

/// Reads the file back through its own embedded profile: the Lab colour of each patch, from a
/// 5 × 5 average at its centre.
fn read_back(path: &Path, expected_icc: &[u8]) -> Vec<Lab> {
    let file = decode(path, Depth::Sixteen).unwrap();
    let icc = file.icc.clone().expect("the file carries its profile");
    assert_eq!(icc, expected_icc, "{}: embedded profile", path.display());
    let profile = ColorProfile::from_icc(icc).unwrap();
    let Buffer::U16(px) = &file.pixels else {
        unreachable!()
    };
    let mut rgb = Vec::new();
    for r in 0..ROWS {
        for c in 0..COLS {
            let cx = ((c as f64 + 0.5) / COLS as f64 * f64::from(file.width)) as usize;
            let cy = ((r as f64 + 0.5) / ROWS as f64 * f64::from(file.height)) as usize;
            let mut sum = [0.0; 3];
            for y in cy - 2..=cy + 2 {
                for x in cx - 2..=cx + 2 {
                    let i = (y * file.width as usize + x) * 3;
                    for (s, v) in sum.iter_mut().zip(&px[i..i + 3]) {
                        *s += f64::from(*v) / 65535.0 / 25.0;
                    }
                }
            }
            rgb.push(sum);
        }
    }
    to_lab(&profile, &rgb)
}

#[test]
fn every_patch_lands_within_one_delta_e_in_every_output() {
    let dir = tempfile::tempdir().unwrap();
    let album = chart_album();
    let lab = colours();
    let chart = dir.path().join("chart.png");
    write_chart(&chart, &album, &lab, 600);

    // A profile that is not built in stands in for a lab's: composited in Adobe RGB, then
    // converted once.
    let lab_profile = ColorProfile::from_icc(lcms2::Profile::new_srgb().icc().unwrap()).unwrap();
    let cases = [
        (
            "srgb.jpg",
            RgbSpace::Srgb.profile(),
            Format::Jpeg { quality: 98 },
        ),
        (
            "srgb.tif",
            RgbSpace::Srgb.profile(),
            Format::Tiff {
                compression: TiffCompression::Lzw,
            },
        ),
        (
            "adobe.tif",
            RgbSpace::AdobeRgb.profile(),
            Format::Tiff {
                compression: TiffCompression::Deflate,
            },
        ),
        ("p3.png", RgbSpace::DisplayP3.profile(), Format::Png),
        (
            "lab.tif",
            lab_profile,
            Format::Tiff {
                compression: TiffCompression::None,
            },
        ),
    ];
    for (name, profile, format) in cases {
        let path = dir.path().join(name);
        export(&album, &chart, &profile, format, &path);
        let got = read_back(&path, profile.icc());
        let worst = lab
            .iter()
            .zip(&got)
            .map(|(a, b)| delta_e00(*a, *b))
            .fold(0.0_f64, f64::max);
        assert!(worst < 1.0, "{name}: worst ΔE00 {worst:.3}");
        println!("{name}: worst ΔE00 {worst:.3}");
    }
}
