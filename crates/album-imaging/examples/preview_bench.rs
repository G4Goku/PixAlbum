//! Preview throughput on a folder of photos. Reads only; the rendered images are discarded.
//!
//! `cargo run --release -p album-imaging --example preview_bench -- <folder> [threads] [limit]`

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use album_imaging::{Kind, classify, render};

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(folder) = args.next().map(PathBuf::from) else {
        eprintln!("usage: preview_bench <folder> [threads] [limit]");
        std::process::exit(2);
    };
    let threads: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(6);
    let limit: usize = args
        .next()
        .and_then(|a| a.parse().ok())
        .unwrap_or(usize::MAX);

    let mut photos: Vec<PathBuf> = std::fs::read_dir(&folder)
        .expect("read the folder")
        .flatten()
        .map(|e| e.path())
        .filter(|p| matches!(classify(p), Kind::Photo(_)))
        .collect();
    photos.sort();
    photos.truncate(limit);
    println!("{} photos, {threads} threads", photos.len());

    let next = AtomicUsize::new(0);
    let failed = AtomicUsize::new(0);
    let slowest = std::sync::Mutex::new(Duration::ZERO);
    let start = Instant::now();
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                while let Some(path) = photos.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let t = Instant::now();
                    if render(path, 1).is_err() {
                        failed.fetch_add(1, Ordering::Relaxed);
                    }
                    let took = t.elapsed();
                    let mut max = slowest.lock().unwrap();
                    *max = (*max).max(took);
                }
            });
        }
    });
    let total = start.elapsed();
    let n = photos.len().max(1) as f64;
    println!(
        "total {:.1} s, {:.0} ms per photo overall, {:.1} photos/s, slowest {} ms, {} failed",
        total.as_secs_f64(),
        total.as_secs_f64() * 1000.0 / n,
        n / total.as_secs_f64(),
        slowest.lock().unwrap().as_millis(),
        failed.load(Ordering::Relaxed),
    );
}
