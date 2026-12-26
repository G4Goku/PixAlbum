//! The export compositor against the editor's parity goldens, and across working spaces.

mod support;

use std::path::Path;

use album_doc::{Album, Background};
use album_export::compose::{Readout, Working, bands, device, render_band};
use album_export::lab::{Lab, delta_e00};
use album_export::profiles::{Conversion, Intent, Pixels, RgbSpace, to_lab};
use album_export::source::Depth;
use album_export::spread::{Conversions, spread_layers};
use album_render::Fonts;
use album_render::ssim::ssim;
use support::{Fixture, album, fixtures, fonts};

/// The goldens' resolution (`fixtures/render/manifest.json`).
const PX_PER_MM: f32 = 3.0;

/// Renders a spread band by band (`band_bytes` per band surface) and joins the bands.
fn render(
    album: &Album,
    index: usize,
    working: &Working,
    readout: Readout,
    band_bytes: usize,
    fonts: &Fonts,
) -> (u32, u32, Vec<u8>) {
    let d = device(album, PX_PER_MM);
    let depth = if readout == Readout::Rgba8 {
        Depth::Eight
    } else {
        Depth::Sixteen
    };
    let layers = spread_layers(
        album,
        index,
        &d,
        &Fixture,
        working,
        depth,
        &Conversions::default(),
    )
    .unwrap();
    let mut pixels = Vec::new();
    for band in bands(d.width, d.height, band_bytes) {
        let b = render_band(
            album, index, PX_PER_MM, &layers, fonts, working, band, readout,
        )
        .unwrap();
        pixels.extend(b.pixels);
    }
    (d.width, d.height, pixels)
}

/// With `EXPORT_DEBUG_DIR` set, writes 8-bit RGBA pixels there as PNG, to look at.
fn debug_png(name: &str, w: u32, h: u32, rgba: &[u8]) {
    if let Some(dir) = std::env::var_os("EXPORT_DEBUG_DIR") {
        image::RgbaImage::from_raw(w, h, rgba.to_vec())
            .unwrap()
            .save(Path::new(&dir).join(name))
            .unwrap();
    }
}

fn goldens() -> Vec<String> {
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(fixtures().join("manifest.json")).unwrap()).unwrap();
    manifest["goldens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g.as_str().unwrap().to_owned())
        .collect()
}

/// 16-bit RGBA to Lab through `space`'s profile.
fn lab_of(space: RgbSpace, rgba16: &[u8]) -> Vec<Lab> {
    let rgb: Vec<[f64; 3]> = rgba16
        .chunks(8)
        .map(|p| {
            let v = |i: usize| f64::from(u16::from_ne_bytes([p[i], p[i + 1]])) / 65535.0;
            [v(0), v(2), v(4)]
        })
        .collect();
    to_lab(&space.profile(), &rgb)
}

#[test]
fn an_srgb_export_matches_the_editor_goldens() {
    let (album, fonts) = (album(), fonts());
    let names = goldens();
    assert_eq!(names.len(), album.spreads.len());
    let working = Working::new(RgbSpace::Srgb);
    for (index, name) in names.iter().enumerate() {
        let (w, h, pixels) = render(&album, index, &working, Readout::Rgba8, usize::MAX, &fonts);
        debug_png(&format!("export-{name}"), w, h, &pixels);
        let golden = image::open(fixtures().join(name)).unwrap().to_rgba8();
        assert_eq!(golden.dimensions(), (w, h), "{name}");
        let score = ssim(&pixels, golden.as_raw(), w as usize, h as usize);
        // The editor shrinks photos with bilinear sampling and no mipmaps (it aliases); export
        // resamples them once with Lanczos3. Photo spreads differ by that much more.
        let photos = spread_layers(
            &album,
            index,
            &device(&album, PX_PER_MM),
            &Fixture,
            &working,
            Depth::Eight,
            &Conversions::default(),
        )
        .unwrap()
        .uses
        .len();
        let min = if photos > 0 { 0.99 } else { 0.995 };
        assert!(score >= min, "{name}: SSIM {score:.5} < {min}");
    }
}

#[test]
fn bands_join_up_into_the_whole_spread() {
    let (album, fonts) = (album(), fonts());
    let working = Working::new(RgbSpace::Srgb);
    let d = device(&album, PX_PER_MM);
    let to8 = |v: &[u8]| {
        v.chunks(2)
            .map(|c| (u16::from_ne_bytes([c[0], c[1]]) >> 8) as u8)
            .collect::<Vec<u8>>()
    };
    for index in 0..album.spreads.len() {
        let (_, _, whole) = render(&album, index, &working, Readout::Rgba16, usize::MAX, &fonts);
        // Seven rows a band: many seams through photos, text and textures.
        let (_, _, banded) = render(
            &album,
            index,
            &working,
            Readout::Rgba16,
            d.width as usize * 8 * 7,
            &fonts,
        );
        assert_eq!(whole.len(), banded.len());
        // Photos, text, textures, gradients, fades and blend layers join exactly. Where a curve
        // or a shadow crosses a seam, Skia cuts it at the band's edge, which moves anti-aliased
        // edge pixels a little: most on spread 17, whose oval and circle clips cross several
        // seams of these 7-row bands (real bands are far taller), and on spread 19, whose
        // ornaments are mostly edge (2.4%).
        let off = whole
            .chunks(2)
            .zip(banded.chunks(2))
            .filter(|(a, b)| {
                u16::from_ne_bytes([a[0], a[1]]).abs_diff(u16::from_ne_bytes([b[0], b[1]])) > 257
            })
            .count();
        let score = ssim(
            &to8(&whole),
            &to8(&banded),
            d.width as usize,
            d.height as usize,
        );
        assert!(score >= 0.999, "spread {}: SSIM {score:.6}", index + 1);
        assert!(
            off * 100 < whole.len() / 2 * 3,
            "spread {}: {off} channels off by more than 1/255",
            index + 1
        );
    }
}

#[test]
fn every_working_space_shows_the_same_colours() {
    let (album, fonts) = (album(), fonts());
    let srgb = Working::new(RgbSpace::Srgb);
    for index in 0..album.spreads.len() {
        let (_, _, base) = render(&album, index, &srgb, Readout::Rgba16, usize::MAX, &fonts);
        let base = lab_of(RgbSpace::Srgb, &base);
        for space in [RgbSpace::AdobeRgb, RgbSpace::DisplayP3] {
            let (_, _, other) = render(
                &album,
                index,
                &Working::new(space),
                Readout::Rgba16,
                usize::MAX,
                &fonts,
            );
            // Into sRGB first: adjusted photos reach colours past sRGB that the wider space
            // keeps and sRGB clips. Clipped alike, a colour converted wrongly still shows.
            let mut clipped = vec![0; other.len()];
            Conversion::new(
                &space.profile(),
                Pixels::Rgba16,
                &RgbSpace::Srgb.profile(),
                Pixels::Rgba16,
                Intent::Relative,
            )
            .unwrap()
            .apply(&other, &mut clipped);
            let other = lab_of(RgbSpace::Srgb, &clipped);
            let mut d: Vec<f64> = base
                .iter()
                .zip(&other)
                .map(|(a, b)| delta_e00(*a, *b))
                .collect();
            d.sort_by(f64::total_cmp);
            let mean = d.iter().sum::<f64>() / d.len() as f64;
            let (p99, max) = (d[d.len() * 99 / 100], d[d.len() - 1]);
            // Opaque colours agree to about 0.1. Anti-aliased edges and see-through layers blend
            // in the working space's own encoding, as any colour-managed compositor does, so
            // they differ a little more; a colour converted wrongly would be off everywhere.
            assert!(
                mean < 1.0 && p99 < 2.0 && max < 3.0,
                "spread {} in {space:?}: ΔE00 mean {mean:.3}, 99th percentile {p99:.3}, max {max:.3}",
                index + 1
            );
        }
    }
}

#[test]
fn pure_red_stays_srgb_red_in_adobe_rgb() {
    let mut album = album();
    album.spreads.truncate(1);
    album.spreads[0].elements.clear();
    album.spreads[0].background = Background::Color {
        color: "#FF0000".into(),
    };
    let fonts = Fonts::none();
    let (_, _, pixels) = render(
        &album,
        0,
        &Working::new(RgbSpace::AdobeRgb),
        Readout::Rgba16,
        usize::MAX,
        &fonts,
    );
    let want = to_lab(&RgbSpace::Srgb.profile(), &[[1.0, 0.0, 0.0]])[0];
    let got = lab_of(RgbSpace::AdobeRgb, &pixels[..8])[0];
    let d = delta_e00(want, got);
    assert!(d < 1.0, "ΔE00 {d:.3}: {got:?} vs {want:?}");
}
