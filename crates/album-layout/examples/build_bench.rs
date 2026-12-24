//! Auto Build bench: a synthetic 400-photo day into a 30-spread album, timed.
//!
//! `cargo run -p album-layout --release --example build_bench -- [photos] [spreads|auto] [preset] [style] [seed] [mixed|uniform]`
//! (defaults: 400, 30, sheet-12x36, editorial, 1, mixed; uniform: every photo a 24 MP
//! landscape). Prints the time, each chapter and spread, what was left out, and how often a
//! spread repeats the layout of the one before.

use std::time::Instant;

use album_doc::{Album, NewAlbum, PhotoRef, builtin_presets};
use album_layout::{BuildOptions, BuildPhoto, Library, PhotoInfo, build};

const MIN: i64 = 60 * 1000;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize, default: &str| args.get(i).cloned().unwrap_or_else(|| default.into());
    let n: usize = arg(0, "400").parse().expect("photos is a number");
    let spreads = arg(1, "30");
    let preset_id = arg(2, "sheet-12x36");
    let style = arg(3, "editorial");
    let seed: u64 = arg(4, "1").parse().expect("seed is a number");
    let uniform = arg(5, "mixed") == "uniform";
    let Some(preset) = builtin_presets().iter().find(|p| p.id == preset_id) else {
        eprintln!("No preset {preset_id}");
        std::process::exit(2);
    };
    let spec = NewAlbum {
        name: "Bench".into(),
        event: "other".into(),
        style: style.clone(),
        preset: preset.clone(),
        spreads: 1,
    };
    let base = Album::new("bench".into(), spec, 0.0).expect("a valid album");
    let photos = shoot(n, seed, uniform);
    let options = BuildOptions {
        density: None,
        spreads: (spreads != "auto").then(|| spreads.parse().expect("spreads is a number or auto")),
        seed,
        ..BuildOptions::default()
    };

    let library = Library::builtin();
    let start = Instant::now();
    let b = build(&base, &photos, &options, library).expect("the build works");
    let took = start.elapsed();

    for c in &b.chapters {
        println!("{}: {} photos on {} spreads", c.name, c.photos, c.spreads);
        for (i, r) in b.spreads[c.first..c.first + c.spreads].iter().enumerate() {
            let s = &b.album.spreads[c.first + i];
            println!(
                "  {:>3} {:<22} {} photos  score {:>5.1}  min {:>4.0} PPI{}",
                c.first + i + 1,
                r.layout,
                s.elements.len(),
                r.score,
                r.min_ppi,
                if r.hero { "  hero" } else { "" }
            );
        }
    }
    let placed: usize = b.chapters.iter().map(|c| c.photos).sum();
    let low = b
        .spreads
        .iter()
        .map(|r| r.score)
        .fold(f64::INFINITY, f64::min);
    let ppi = b
        .spreads
        .iter()
        .map(|r| r.min_ppi)
        .fold(f64::INFINITY, f64::min);
    println!(
        "{n} photos -> {} spreads in {} chapters on {preset_id} ({style}) in {:.0} ms",
        b.album.spreads.len(),
        b.chapters.len(),
        took.as_secs_f64() * 1000.0
    );
    println!(
        "placed {placed}, left out {} ({} below the DPI), lowest score {low:.1}, lowest PPI {ppi:.0}",
        b.left_out.len(),
        b.low_ppi.len()
    );
    let repeats = b
        .spreads
        .windows(2)
        .filter(|w| w[0].layout == w[1].layout)
        .count();
    println!(
        "neighbour repeats: {repeats} of {}",
        b.spreads.len().saturating_sub(1)
    );
}

/// Five events, 90 minutes apart; mostly 24 MP landscapes, a third portraits, some 4 MP
/// photos (or, `uniform`, only 24 MP landscapes); stars 0–5 and about one in ten picked.
fn shoot(n: usize, seed: u64, uniform: bool) -> Vec<BuildPhoto> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = |m: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) % m
    };
    let per = n.div_ceil(5);
    let mut t = 0;
    (0..n)
        .map(|i| {
            if i > 0 && i % per == 0 {
                t += 90 * MIN;
            }
            t += 10_000 + next(40_000) as i64;
            let (width, height) = match next(20) {
                _ if uniform => (6000, 4000),
                0..=11 => (6000, 4000),
                12..=17 => (4000, 6000),
                _ => (2400, 1600),
            };
            BuildPhoto {
                photo: PhotoRef {
                    id: i as u32 + 1,
                    fp: String::new(),
                },
                taken_ms: Some(t),
                info: PhotoInfo {
                    width,
                    height,
                    faces: Vec::new(),
                    rating: next(6) as u8,
                    pick: next(10) == 0,
                },
            }
        })
        .collect()
}
