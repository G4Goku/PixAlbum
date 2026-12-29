//! Times a whole export: 40 spreads of 12 × 36 in at 300 DPI (about 40 MP each), six 24 MP
//! originals per spread (one full page, a 2 × 2 grid, one turned frame) and a title, written
//! as JPEG (quality 95, sRGB). The 24 originals are made once and kept in `<work>/originals`;
//! the export goes to `<work>/out`, is run again to time a resume, then deleted.
//!
//! `cargo run --release -p album-export --example export_bench -- <work> [threads] [memory MB] [tiff16]`

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;

use album_doc::{
    Album, Background, Element, PhotoFrame, PhotoRef, Rect, Size, Spread, TextBox, album_from_json,
};
use album_export::encode::TiffCompression;
use album_export::run::{Export, Limits, Progress, run};
use album_export::settings::{ExportSettings, FileKind};
use album_export::source::{Source, Sources};

const ORIGINALS: u32 = 24;
const SPREADS: u32 = 40;
const PER_SPREAD: u32 = 6;
const IN: f64 = 25.4;

/// A photo-like 6000 × 4000 picture: gradient, soft shapes and sensor-like noise.
fn picture(seed: u32) -> Vec<u8> {
    let (w, h) = (6000u32, 4000u32);
    let mut rng = seed.wrapping_mul(2_654_435_761).max(1);
    let mut next = move || {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        rng
    };
    let shapes: Vec<(i64, i64, i64, [i32; 3])> = (0..6)
        .map(|_| {
            (
                i64::from(next() % w),
                i64::from(next() % h),
                300 + i64::from(next() % 900),
                [0, 1, 2].map(|_| (next() % 200) as i32 + 30),
            )
        })
        .collect();
    let tint = (seed * 37 % 60) as i32;
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for y in 0..h {
        for x in 0..w {
            let t = (y * 255 / h) as i32;
            let mut px = [120 + tint - t / 3, 140 - t / 4, 200 - t / 2 - tint];
            for &(cx, cy, r, c) in &shapes {
                let (dx, dy) = (i64::from(x) - cx, i64::from(y) - cy);
                if dx * dx + dy * dy < r * r {
                    px = c;
                }
            }
            rgb.extend(px.map(|v| (v + (next() % 11) as i32 - 5).clamp(0, 255) as u8));
        }
    }
    rgb
}

fn originals(dir: &Path) -> Vec<PathBuf> {
    std::fs::create_dir_all(dir).unwrap();
    (1..=ORIGINALS)
        .map(|i| {
            let path = dir.join(format!("original-{i:02}.jpg"));
            if !path.exists() {
                let t = Instant::now();
                std::fs::write(
                    &path,
                    album_imaging::testkit::jpeg_from_rgb(6000, 4000, &picture(i)),
                )
                .unwrap();
                println!(
                    "made {} in {:.1} s",
                    path.display(),
                    t.elapsed().as_secs_f64()
                );
            }
            path
        })
        .collect()
}

struct Files(Vec<PathBuf>);

impl Sources for Files {
    fn source(&self, photo: u32) -> Option<Source> {
        self.0.get(photo as usize - 1).map(|p| Source {
            path: p.clone(),
            orientation: 1,
        })
    }
}

fn frame(id: u32, photo: u32, rect: Rect, rotation: f64) -> Element {
    let mut f = PhotoFrame::new(id, rect);
    f.photo = Some(PhotoRef {
        id: photo,
        fp: String::new(),
    });
    f.rotation = rotation;
    Element::Photo(f)
}

/// 40 spreads of 12 × 36 in, each with six photos and a title.
fn album() -> Album {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/render/album.json");
    let mut album = album_from_json(&std::fs::read(fixture).unwrap()).unwrap();
    album.name = "Bench".into();
    album.preset.page = Size {
        w: 18.0 * IN,
        h: 12.0 * IN,
    };
    album.preset.dpi = 300;
    let (pw, ph, b) = (18.0 * IN, 12.0 * IN, album.preset.bleed_mm);
    let mut id = 1000;
    let mut next_id = || {
        id += 1;
        id
    };
    album.spreads = (0..SPREADS)
        .map(|s| {
            let photo = |k: u32| (s * PER_SPREAD + k) % ORIGINALS + 1;
            let (cell_w, cell_h) = ((pw - 3.0 * 15.0) / 2.0, (ph - 3.0 * 15.0) / 2.0);
            let mut elements = vec![frame(
                next_id(),
                photo(0),
                Rect {
                    x: -b,
                    y: -b,
                    w: pw + b,
                    h: ph + 2.0 * b,
                },
                0.0,
            )];
            for k in 0..4u32 {
                let (cx, cy) = (f64::from(k % 2), f64::from(k / 2));
                let r = Rect {
                    x: pw + 15.0 + cx * (cell_w + 15.0),
                    y: 15.0 + cy * (cell_h + 15.0),
                    w: cell_w,
                    h: cell_h,
                };
                elements.push(frame(next_id(), photo(1 + k), r, 0.0));
            }
            elements.push(frame(
                next_id(),
                photo(5),
                Rect {
                    x: pw - 90.0,
                    y: ph - 110.0,
                    w: 150.0,
                    h: 100.0,
                },
                8.0,
            ));
            elements.push(Element::Text(TextBox::new(
                next_id(),
                Rect {
                    x: 30.0,
                    y: 30.0,
                    w: 300.0,
                    h: 30.0,
                },
                "Anu & Rahul",
                "Playfair Display",
                48.0,
            )));
            Spread {
                id: s + 1,
                background: Background::Color {
                    color: "#ffffff".into(),
                },
                elements,
                template: None,
                chapter: None,
                design: None,
            }
        })
        .collect();
    album
}

struct Count(AtomicU32);

impl Progress for Count {
    fn spread_done(&self) {
        let n = self.0.fetch_add(1, Ordering::Relaxed) + 1;
        if n.is_multiple_of(10) {
            println!("  {n} spreads");
        }
    }
}

#[cfg(windows)]
fn peak_memory_mb() -> Option<f64> {
    let script = format!("(Get-Process -Id {}).PeakWorkingSet64", std::process::id());
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse::<f64>()
        .ok()
        .map(|b| b / 1e6)
}

#[cfg(not(windows))]
fn peak_memory_mb() -> Option<f64> {
    None
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(work) = args.first().map(PathBuf::from) else {
        eprintln!("usage: export_bench <work folder> [threads] [memory MB] [tiff16]");
        std::process::exit(2);
    };
    let mut limits = Limits::default();
    if let Some(t) = args.get(1) {
        limits.threads = t.parse().expect("threads is a number");
    }
    if let Some(m) = args.get(2) {
        limits.memory = m.parse::<usize>().expect("memory is a number of MB") << 20;
    }
    let sources = Files(originals(&work.join("originals")));
    let album = album();
    let mut settings = ExportSettings {
        format: FileKind::Jpeg { quality: 95 },
        ..ExportSettings::for_album(&album)
    };
    if args.get(3).is_some_and(|a| a == "tiff16") {
        settings.format = FileKind::Tiff {
            bits: 16,
            compression: TiffCompression::Lzw,
        };
    }
    let out = work.join("out");
    let _ = std::fs::remove_dir_all(&out);
    let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    let export = Export {
        album: &album,
        settings: &settings,
        folder: &out,
        sources: &sources,
        fonts_dir: Some(&fonts),
        looks: &album_doc::Looks::builtin(),
        fonts: &album_doc::CustomFonts::bundled(),
        limits,
    };
    println!(
        "exporting {SPREADS} spreads, {} threads, {} MB budget, {:?}",
        limits.threads,
        limits.memory >> 20,
        settings.format
    );
    let t = Instant::now();
    let outcome = run(&export, &Count(AtomicU32::new(0))).expect("export");
    let secs = t.elapsed().as_secs_f64();
    let bytes: u64 = outcome.files.iter().map(|(_, f)| f.bytes).sum();
    let (w, h) = outcome
        .files
        .first()
        .map(|(_, f)| (f.width, f.height))
        .unwrap_or_default();
    println!(
        "export: {secs:.1} s ({:.2} s a spread), {} files of {w} x {h} px, {:.0} MB",
        secs / f64::from(SPREADS),
        outcome.files.len(),
        bytes as f64 / 1e6
    );
    let t = Instant::now();
    let again = run(&export, &()).expect("resume");
    println!(
        "resume: {:.2} s, {} reused",
        t.elapsed().as_secs_f64(),
        again.reused
    );
    if let Some(mb) = peak_memory_mb() {
        println!("peak memory: {mb:.0} MB");
    }
    std::fs::remove_dir_all(&out).expect("remove the export");
}
