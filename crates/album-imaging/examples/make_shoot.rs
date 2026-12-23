//! Writes a small multi-camera test shoot (JPEGs with EXIF) for checking camera times, missing
//! files and client lists in the app, and for seeding benchmarks. Everything goes under `<out>`.
//!
//! - `nikon/DSC_0001..0024.jpg`: Nikon Z 6, clock right, from 15:00 every 3 minutes.
//! - `canon/IMG_0001..0016.jpg`: Canon EOS R6, clock 8 hours ahead.
//! - `canon2/IMG_0001..0006.jpg`: a second Canon EOS R6, clock 3 min 12 s behind (same names as
//!   the first Canon, as two bodies with fresh cards would have).
//!
//! `cargo run -p album-imaging --features testkit --example make_shoot -- <out>`

use std::fs;
use std::path::Path;

use album_imaging::testkit::{self, ExifSpec};

struct Camera {
    folder: &'static str,
    prefix: &'static str,
    count: u32,
    model: (&'static str, &'static str, &'static str),
    /// Seconds after 2026-12-20 15:00:00 of the first photo, and between photos.
    start_s: i64,
    step_s: i64,
}

fn clock(seconds_after_three: i64) -> &'static str {
    let t = 15 * 3600 + seconds_after_three;
    let (day, t) = (20 + t.div_euclid(86_400), t.rem_euclid(86_400));
    let text = format!(
        "2026:12:{day:02} {:02}:{:02}:{:02}",
        t / 3600,
        t % 3600 / 60,
        t % 60
    );
    Box::leak(text.into_boxed_str())
}

fn main() {
    let Some(out) = std::env::args().nth(1) else {
        eprintln!("usage: make_shoot <out folder>");
        std::process::exit(2);
    };
    let cameras = [
        Camera {
            folder: "nikon",
            prefix: "DSC",
            count: 24,
            model: ("NIKON CORPORATION", "NIKON Z 6", "6001234"),
            start_s: 0,
            step_s: 180,
        },
        Camera {
            folder: "canon",
            prefix: "IMG",
            count: 16,
            model: ("Canon", "Canon EOS R6", "031100"),
            start_s: 8 * 3600 + 90,
            step_s: 240,
        },
        Camera {
            folder: "canon2",
            prefix: "IMG",
            count: 6,
            model: ("Canon", "Canon EOS R6", "045700"),
            start_s: 300 - 192,
            step_s: 600,
        },
    ];
    let mut seed = 0u8;
    let mut written = 0;
    for cam in &cameras {
        let dir = Path::new(&out).join(cam.folder);
        fs::create_dir_all(&dir).expect("create the output folder");
        for i in 0..cam.count {
            seed = seed.wrapping_add(7);
            let spec = ExifSpec {
                date: Some(clock(cam.start_s + i64::from(i) * cam.step_s)),
                make: Some(cam.model.0),
                model: Some(cam.model.1),
                serial: Some(cam.model.2),
                thumbnail: true,
                ..ExifSpec::default()
            };
            let (w, h) = if i % 5 == 4 { (800, 1200) } else { (1200, 800) };
            let bytes = testkit::with_exif(&testkit::jpeg(w, h, seed), &spec);
            let name = format!("{}_{:04}.jpg", cam.prefix, i + 1);
            fs::write(dir.join(name), bytes).expect("write a photo");
            written += 1;
        }
    }
    println!("wrote {written} photos under {out}");
}
