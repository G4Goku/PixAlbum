//! Writes a large stand-in shoot for the performance pass: `count` (default 2,000) 24 MP JPEGs
//! with EXIF, as one camera would make them over an afternoon. The pixels are gradients, shapes
//! and sensor-like noise, so files are about as large, and as slow to decode, as real ones.
//! Only `BASES` distinct images are encoded; each file gets its own EXIF (time, thumbnail), so
//! its bytes and fingerprint differ. Every fifth photo is portrait by its Orientation tag, as
//! cameras do it. Everything goes under `<out>`.
//!
//! `cargo run --release -p album-imaging --features testkit --example make_bench_shoot -- <out> [count]`

use std::fs;
use std::path::Path;
use std::time::Instant;

use album_imaging::testkit::{self, ExifSpec};

const WIDTH: u32 = 6000;
const HEIGHT: u32 = 4000;
const BASES: usize = 24;
/// Noise amplitude (Â± levels): sets how much detail the encoder has to keep, hence file size.
const NOISE: i32 = 5;

/// A photo-like picture: a sky-to-ground gradient, a few soft-edged shapes, and noise.
fn base(seed: u32) -> Vec<u8> {
    let mut rng = seed.wrapping_mul(2_654_435_761).max(1);
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let shapes: Vec<(i64, i64, i64, [i32; 3])> = (0..6)
        .map(|_| {
            let r = 300 + i64::from(next() % 900);
            let c = [0, 1, 2].map(|_| (next() % 200) as i32 + 30);
            (i64::from(next() % WIDTH), i64::from(next() % HEIGHT), r, c)
        })
        .collect();
    let tint = (seed * 37 % 60) as i32;
    let mut rgb = Vec::with_capacity((WIDTH * HEIGHT * 3) as usize);
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let t = (y * 255 / HEIGHT) as i32;
            let mut px = [120 + tint - t / 3, 140 - t / 4, 200 - t / 2 - tint];
            for &(cx, cy, r, c) in &shapes {
                let (dx, dy) = (i64::from(x) - cx, i64::from(y) - cy);
                if dx * dx + dy * dy < r * r {
                    px = c;
                }
            }
            for v in px {
                let n = (next() % (2 * NOISE as u32 + 1)) as i32 - NOISE;
                rgb.push((v + n).clamp(0, 255) as u8);
            }
        }
    }
    rgb
}

fn clock(second: u32) -> &'static str {
    let t = 14 * 3600 + second;
    let text = format!(
        "2026:12:19 {:02}:{:02}:{:02}",
        t / 3600,
        t % 3600 / 60,
        t % 60
    );
    Box::leak(text.into_boxed_str())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(out) = args.first() else {
        eprintln!("usage: make_bench_shoot <out folder> [count]");
        std::process::exit(2);
    };
    let count: u32 = args
        .get(1)
        .map_or(2000, |c| c.parse().expect("count is a number"));
    let dir = Path::new(out);
    fs::create_dir_all(dir).expect("create the output folder");

    let start = Instant::now();
    let bases: Vec<Vec<u8>> = std::thread::scope(|s| {
        let jobs: Vec<_> = (0..BASES.min(count as usize))
            .map(|i| s.spawn(move || testkit::jpeg_from_rgb(WIDTH, HEIGHT, &base(i as u32 + 1))))
            .collect();
        jobs.into_iter()
            .map(|j| j.join().expect("encode"))
            .collect()
    });
    let avg = bases.iter().map(Vec::len).sum::<usize>() / bases.len().max(1);
    println!(
        "encoded {} base images ({:.1} MB each) in {:.1} s",
        bases.len(),
        avg as f64 / 1e6,
        start.elapsed().as_secs_f64()
    );

    let start = Instant::now();
    let mut bytes = 0u64;
    for i in 0..count {
        let spec = ExifSpec {
            date: Some(clock(i * 4)),
            make: Some("SONY"),
            model: Some("ILCE-7M4"),
            serial: Some("4012345"),
            lens: Some("FE 24-70mm F2.8 GM II"),
            iso: Some(400),
            exposure: Some((1, 250)),
            fnumber: Some((28, 10)),
            focal: Some((50, 1)),
            orientation: Some(if i % 5 == 4 { 6 } else { 1 }),
            thumbnail: true,
            ..ExifSpec::default()
        };
        let file = testkit::with_exif(&bases[i as usize % bases.len()], &spec);
        bytes += file.len() as u64;
        fs::write(dir.join(format!("DSC{:05}.JPG", i + 1)), file).expect("write a photo");
    }
    println!(
        "wrote {count} photos ({:.1} GB) under {out} in {:.1} s",
        bytes as f64 / 1e9,
        start.elapsed().as_secs_f64()
    );
}
