//! Auto Build bench: a synthetic 400-photo day into a 30-spread album, timed.
//!
//! `cargo run -p album-layout --release --example build_bench -- [photos] [spreads|auto] [preset] [style] [seed] [mixed|uniform] [simple|half|creative]`
//! (defaults: 400, 30, sheet-12x36, editorial, 1, mixed, simple; uniform: every photo a 24 MP
//! landscape; the last says how much to use the album designs, half for designs and plain
//! layouts in turns). Prints the time, each chapter and spread, what was left out, and how often a
//! spread repeats the layout of the one before. Then the photo checks: the same shoot unculled
//! (no stars or picks) with keep scores, faulty shots and bursts, built without the checks and
//! with them.

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use album_doc::{Album, NewAlbum, PhotoRef, builtin_presets};
use album_layout::{Build, BuildOptions, BuildPhoto, Library, Mix, PhotoInfo, build};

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
    let designs = match arg(6, "simple").as_str() {
        "creative" => Mix::Creative,
        "half" => Mix::Mixed,
        _ => Mix::Simple,
    };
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
        designs,
        ..BuildOptions::default()
    };

    let library = Library::builtin();
    let start = Instant::now();
    let b = build(&base, &photos, &options, library, None).expect("the build works");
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
    let designed: Vec<&str> = b
        .spreads
        .iter()
        .filter(|r| r.design)
        .map(|r| r.layout.as_str())
        .collect();
    let heroes = b.spreads.iter().filter(|r| r.hero).count();
    let different = designed.iter().collect::<HashSet<_>>().len();
    println!(
        "album designs: {} of {} spreads that are not openers, {different} different",
        designed.len(),
        b.spreads.len() - heroes
    );

    let checked = unculled(&photos, seed);
    let stripped: Vec<BuildPhoto> = checked
        .iter()
        .map(|p| BuildPhoto {
            info: PhotoInfo {
                keep: None,
                burst: None,
                ..p.info.clone()
            },
            ..p.clone()
        })
        .collect();
    println!("photo checks, unculled shoot (no stars or picks):");
    for (name, given) in [("without", &stripped), ("with", &checked)] {
        let start = Instant::now();
        let b = build(&base, given, &options, library, None).expect("the build works");
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        println!("  {name:<7} {}  {ms:.0} ms", checks_line(&b, &checked));
    }
}

/// `photos` with no stars or picks, keep scores (one in ten faulty, 20–45; the rest 55–99) and
/// bursts: about one photo in seven starts one of 2–4 shots, led by the best score.
fn unculled(photos: &[BuildPhoto], seed: u64) -> Vec<BuildPhoto> {
    let mut state = seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1;
    let mut next = |m: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) % m
    };
    let mut out: Vec<BuildPhoto> = photos.to_vec();
    for p in &mut out {
        p.info.rating = 0;
        p.info.pick = false;
        p.info.keep = Some(if next(10) == 0 {
            20 + next(26) as u8
        } else {
            55 + next(45) as u8
        });
    }
    let mut i = 0;
    while i < out.len() {
        if next(7) == 0 {
            let end = (i + 2 + next(3) as usize).min(out.len());
            // The first of the best, as `thin_bursts` keeps it.
            let lead = out[i..end]
                .iter()
                .rev()
                .max_by_key(|p| p.info.keep)
                .map(|p| p.photo.id);
            for p in &mut out[i..end] {
                p.info.burst = lead;
            }
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

/// The mean keep score placed and left out, faulty shots and extra burst shots placed, and the
/// heroes that are their chapter's best-scored wide photo.
fn checks_line(b: &Build, checked: &[BuildPhoto]) -> String {
    let info: HashMap<u32, &PhotoInfo> = checked.iter().map(|p| (p.photo.id, &p.info)).collect();
    let keep = |id: &u32| f64::from(info[id].keep.unwrap_or(0));
    let ids_in = |s: &album_doc::Spread| -> Vec<u32> {
        s.elements
            .iter()
            .filter_map(|e| match e {
                album_doc::Element::Photo(f) => f.photo.as_ref().map(|p| p.id),
                _ => None,
            })
            .collect()
    };
    let placed: Vec<u32> = b.album.spreads.iter().flat_map(ids_in).collect();
    let out: Vec<u32> = b.left_out.iter().map(|l| l.photo).collect();
    let mean = |ids: &[u32]| {
        if ids.is_empty() {
            return 0.0;
        }
        ids.iter().map(keep).sum::<f64>() / ids.len() as f64
    };
    let faulty = placed.iter().filter(|id| keep(id) < 46.0).count();
    let extras = placed
        .iter()
        .filter(|id| info[*id].burst.is_some_and(|lead| lead != **id))
        .count();
    let set: HashSet<u32> = placed.iter().copied().collect();
    let mut heroes = (0, 0);
    for c in &b.chapters {
        if !b.spreads[c.first].hero {
            continue;
        }
        let spreads = &b.album.spreads[c.first..c.first + c.spreads];
        let wide = spreads.iter().flat_map(ids_in).filter(|id| {
            let p = info[id];
            f64::from(p.width) >= 1.25 * f64::from(p.height) && set.contains(id)
        });
        let top = wide.map(|id| keep(&id)).fold(0.0, f64::max);
        heroes.1 += 1;
        if ids_in(&spreads[0]).iter().all(|id| keep(id) >= top) {
            heroes.0 += 1;
        }
    }
    format!(
        "placed {} (keep {:.1}), left out {} (keep {:.1}); faulty placed {faulty}, extra burst shots placed {extras}; heroes at the chapter's top score {}/{}",
        placed.len(),
        mean(&placed),
        out.len(),
        mean(&out),
        heroes.0,
        heroes.1
    )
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
                    ..PhotoInfo::default()
                },
            }
        })
        .collect()
}
