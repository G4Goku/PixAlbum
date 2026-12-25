//! How well the culling measures find soft, dark, bright and noisy photos and near-duplicates,
//! and how fast they run. Each base picture gets known faults; every version is stored as a
//! quality-85 JPEG at preview size (as the app's previews are) and measured from that.
//!
//! `cargo run --release -p album-imaging --features testkit --example cull_bench -- [folder] [--bases N]`
//!
//! Without a folder the bases are generated scenes. With one, its JPEGs are the bases (read
//! only; nothing is written anywhere). Bases that are themselves very dark or bright are skipped,
//! since their faults could not be told apart.

use std::io::Cursor;
use std::path::PathBuf;
use std::time::Instant;

use album_imaging::analysis::{Metrics, hash_distance, measure, measure_jpeg};
use album_imaging::degrade::{Degrade, degrade, textured_scene};
use album_imaging::judge::{BRIGHT, DARK, NEAR_HASH, NOISY, SOFT, Shoot};
use album_imaging::{PREVIEW_EDGE, fit};
use image::codecs::jpeg::JpegEncoder;
use image::{RgbImage, imageops};

/// Versions made of every base: the fault and the issues it should raise. Near-copies (`same`)
/// should also hash close to the base.
struct Version {
    name: &'static str,
    fault: Option<Degrade>,
    expect: u8,
    same: bool,
}

const VERSIONS: &[Version] = &[
    Version {
        name: "original",
        fault: None,
        expect: 0,
        same: true,
    },
    Version {
        name: "slight blur",
        fault: Some(Degrade::Blur(0.4)),
        expect: 0,
        same: true,
    },
    Version {
        name: "a bit dark",
        fault: Some(Degrade::Exposure(-0.5)),
        expect: 0,
        same: true,
    },
    Version {
        name: "a bit bright",
        fault: Some(Degrade::Exposure(0.3)),
        expect: 0,
        same: true,
    },
    Version {
        name: "light noise",
        fault: Some(Degrade::Noise(2.0)),
        expect: 0,
        same: true,
    },
    Version {
        name: "shifted",
        fault: Some(Degrade::Shift(6, 3)),
        expect: 0,
        same: true,
    },
    Version {
        name: "reframed",
        fault: Some(Degrade::Crop(0.97)),
        expect: 0,
        same: true,
    },
    Version {
        name: "soft",
        fault: Some(Degrade::Blur(1.5)),
        expect: SOFT,
        same: true,
    },
    Version {
        name: "very soft",
        fault: Some(Degrade::Blur(3.0)),
        expect: SOFT,
        same: false,
    },
    Version {
        name: "shake",
        fault: Some(Degrade::Motion(9)),
        expect: SOFT,
        same: false,
    },
    Version {
        name: "dark",
        fault: Some(Degrade::Exposure(-2.5)),
        expect: DARK,
        same: false,
    },
    Version {
        name: "bright",
        fault: Some(Degrade::Exposure(2.0)),
        expect: BRIGHT,
        same: false,
    },
    Version {
        name: "noisy",
        fault: Some(Degrade::Noise(12.0)),
        expect: NOISY,
        same: false,
    },
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let wanted: usize = args
        .iter()
        .position(|a| a == "--bases")
        .and_then(|i| args.get(i + 1))
        .and_then(|n| n.parse().ok())
        .unwrap_or(40);
    let folder = args
        .first()
        .filter(|a| !a.starts_with("--"))
        .map(PathBuf::from);

    let started = Instant::now();
    let bases = bases(folder, wanted);
    println!(
        "{} bases × {} versions, made in {:.1} s",
        bases.len(),
        VERSIONS.len(),
        started.elapsed().as_secs_f32()
    );

    // Every version as a preview-like JPEG, with its base index and version index.
    let mut files: Vec<(usize, usize, Vec<u8>)> = Vec::new();
    for (b, base) in bases.iter().enumerate() {
        for (v, version) in VERSIONS.iter().enumerate() {
            let img = match version.fault {
                Some(f) => degrade(base, f, (b * 31 + v) as u64),
                None => base.clone(),
            };
            files.push((b, v, jpeg(&img)));
        }
    }

    // Speed: decode and measure, on one thread and on all.
    let t = Instant::now();
    let probe = files.len().min(40);
    for (_, _, bytes) in files.iter().take(probe) {
        measure_jpeg(bytes).expect("decodes");
    }
    let one = probe as f32 / t.elapsed().as_secs_f32();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let t = Instant::now();
    let metrics = measure_all(&files, threads);
    let all = files.len() as f32 / t.elapsed().as_secs_f32();
    println!("speed: {one:.0} photos/s on one thread, {all:.0} photos/s on {threads}");

    if args.iter().any(|a| a == "--figures") {
        figures(&files, &metrics);
    }
    report(&files, &metrics, bases.len());
}

/// The median of each measure per version, for setting the limits.
fn figures(files: &[(usize, usize, Vec<u8>)], metrics: &[Metrics]) {
    println!("version        acuity  luma  shadow  high  clipH  clipL  noise");
    for (v, version) in VERSIONS.iter().enumerate() {
        let of: Vec<&Metrics> = files
            .iter()
            .zip(metrics)
            .filter(|((_, vv, _), _)| *vv == v)
            .map(|(_, m)| m)
            .collect();
        let med = |f: &dyn Fn(&Metrics) -> f32| {
            let mut x: Vec<f32> = of.iter().map(|m| f(m)).collect();
            x.sort_by(f32::total_cmp);
            let lo = x[x.len() / 10];
            let mid = x[x.len() / 2];
            let hi = x[x.len() * 9 / 10];
            format!("{lo:.2}/{mid:.2}/{hi:.2}")
        };
        println!(
            "{:<13} {} {} {} {} {} {} {}",
            version.name,
            med(&|m| m.acuity),
            med(&|m| m.luma),
            med(&|m| m.shadows),
            med(&|m| m.highlights),
            med(&|m| m.clip_high),
            med(&|m| m.clip_low),
            med(&|m| m.noise)
        );
    }
}

fn bases(folder: Option<PathBuf>, wanted: usize) -> Vec<RgbImage> {
    let mut out = Vec::new();
    let usable = |img: &RgbImage| {
        let m = measure(img);
        (0.25..=0.72).contains(&m.luma) && m.clip_high < 0.05 && m.clip_low < 0.1
    };
    match folder {
        Some(dir) => {
            let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
                .expect("folder readable")
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| {
                    p.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                        e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg")
                    })
                })
                .collect();
            paths.sort();
            for path in paths {
                if out.len() >= wanted {
                    break;
                }
                let Ok(img) = image::open(&path) else {
                    continue;
                };
                let img = img.into_rgb8();
                let (w, h) = fit(img.width(), img.height(), PREVIEW_EDGE);
                let img = imageops::resize(&img, w, h, imageops::FilterType::Lanczos3);
                if usable(&img) {
                    out.push(img);
                }
            }
        }
        None => {
            let mut seed = 0;
            while out.len() < wanted {
                seed += 1;
                let (w, h) = if seed % 5 == 0 {
                    (1365, 2048)
                } else {
                    (2048, 1365)
                };
                let img = textured_scene(seed, w, h);
                if usable(&img) {
                    out.push(img);
                }
            }
        }
    }
    out
}

fn jpeg(img: &RgbImage) -> Vec<u8> {
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(Cursor::new(&mut out), 85)
        .encode_image(img)
        .expect("encodes");
    out
}

fn measure_all(files: &[(usize, usize, Vec<u8>)], threads: usize) -> Vec<Metrics> {
    let chunk = files.len().div_ceil(threads).max(1);
    std::thread::scope(|s| {
        let parts: Vec<_> = files
            .chunks(chunk)
            .map(|part| {
                s.spawn(move || {
                    part.iter()
                        .map(|(_, _, b)| measure_jpeg(b).expect("decodes"))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        parts
            .into_iter()
            .flat_map(|p| p.join().expect("no panic"))
            .collect()
    })
}

fn report(files: &[(usize, usize, Vec<u8>)], metrics: &[Metrics], bases: usize) {
    let shoot = Shoot::new(metrics);
    println!(
        "shoot middle: acuity {:.3}, noise {:.2}",
        shoot.acuity, shoot.noise
    );
    let verdicts: Vec<_> = metrics.iter().map(|m| shoot.judge(m)).collect();

    println!("issue    precision  recall   (flagged / expected)");
    for (bit, name) in [
        (SOFT, "soft"),
        (DARK, "dark"),
        (BRIGHT, "bright"),
        (NOISY, "noisy"),
    ] {
        let (mut tp, mut fp, mut fn_) = (0, 0, 0);
        for ((_, v, _), verdict) in files.iter().zip(&verdicts) {
            let expected = VERSIONS[*v].expect & bit != 0;
            let flagged = verdict.issues & bit != 0;
            match (expected, flagged) {
                (true, true) => tp += 1,
                (false, true) => fp += 1,
                (true, false) => fn_ += 1,
                _ => {}
            }
        }
        let p = tp as f32 / (tp + fp).max(1) as f32;
        let r = tp as f32 / (tp + fn_).max(1) as f32;
        println!(
            "{name:<8} {p:>9.2}  {r:>6.2}   ({} / {})",
            tp + fp,
            tp + fn_
        );
    }

    // Wrong flags per version, to see which faults are confused.
    let mut wrong: Vec<String> = Vec::new();
    for (v, version) in VERSIONS.iter().enumerate() {
        let bad = files
            .iter()
            .zip(&verdicts)
            .filter(|((_, vv, _), verdict)| *vv == v && verdict.issues != version.expect)
            .count();
        if bad > 0 {
            wrong.push(format!("{} {bad}", version.name));
        }
    }
    println!(
        "versions judged otherwise than expected: {}",
        if wrong.is_empty() {
            "none".to_owned()
        } else {
            wrong.join(", ")
        }
    );
    if std::env::args().any(|a| a == "--misses") {
        for ((_, v, _), (m, verdict)) in files.iter().zip(metrics.iter().zip(&verdicts)) {
            let version = &VERSIONS[*v];
            if verdict.issues != version.expect && matches!(version.name, "bright" | "shake") {
                println!(
                    "  {} got {:#04b}: acuity {:.2} luma {:.2} shadows {:.2} highlights {:.2} clipH {:.3}",
                    version.name,
                    verdict.issues,
                    m.acuity,
                    m.luma,
                    m.shadows,
                    m.highlights,
                    m.clip_high
                );
            }
        }
    }

    // Near-duplicates: versions of one base hash close; originals of different bases do not.
    let index = |b: usize, v: usize| b * VERSIONS.len() + v;
    let (mut same_ok, mut same_all) = (0, 0);
    for b in 0..bases {
        let h = metrics[index(b, 0)].hash;
        for (v, version) in VERSIONS.iter().enumerate().skip(1) {
            if version.same {
                same_all += 1;
                same_ok += usize::from(hash_distance(h, metrics[index(b, v)].hash) <= NEAR_HASH);
            }
        }
    }
    let (mut apart_bad, mut apart_all) = (0, 0);
    for a in 0..bases {
        for b in a + 1..bases {
            apart_all += 1;
            apart_bad += usize::from(
                hash_distance(metrics[index(a, 0)].hash, metrics[index(b, 0)].hash) <= NEAR_HASH,
            );
        }
    }
    println!(
        "near-duplicates: {same_ok}/{same_all} copies matched; {apart_bad}/{apart_all} pairs of different scenes matched"
    );

    // Best of a burst: among the sharp copies and the soft and shaken ones, the best score.
    let burst = ["original", "shifted", "reframed", "soft", "shake"];
    let sharp = ["original", "shifted", "reframed"];
    let mut right = 0;
    for b in 0..bases {
        let best = VERSIONS
            .iter()
            .enumerate()
            .filter(|(_, v)| burst.contains(&v.name))
            .max_by_key(|(v, _)| verdicts[index(b, *v)].score)
            .map(|(_, v)| v.name)
            .unwrap_or_default();
        right += usize::from(sharp.contains(&best));
    }
    println!("best of a burst is a sharp shot: {right}/{bases}");
}
