//! A review sheet: every layout that fits a preset in a style, as wireframes on one PNG.
//!
//! `cargo run -p album-layout --example layout_sheet -- <out.png> [preset] [style] [id prefix]`
//! (defaults: sheet-12x36, editorial, every layout). The prefix `designs` draws the album designs. Prints the number on each cell and its id.
//! Gold slots are heroes; the red line is the fold; the dark border is the bleed.

use album_doc::{Background, builtin_presets};
use album_layout::{Library, Role};
use image::{Rgb, RgbImage};

const CELL_W: u32 = 300;
const COLUMNS: u32 = 6;
const PAD: u32 = 16;
const LABEL: u32 = 18;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = args.first().map_or("layout-sheet.png", String::as_str);
    let preset_id = args.get(1).map_or("sheet-12x36", String::as_str);
    let style = args.get(2).map_or("editorial", String::as_str);
    let prefix = args.get(3).map_or("", String::as_str);
    let Some(preset) = builtin_presets().iter().find(|p| p.id == preset_id) else {
        eprintln!("No preset {preset_id}");
        std::process::exit(2);
    };
    let tokens = album_layout::tokens_for(style, preset);
    let (library, prefix) = if prefix == "designs" {
        (Library::album_designs(), "")
    } else {
        (Library::builtin(), prefix)
    };
    let fits: Vec<_> = library
        .fitting(preset, style)
        .into_iter()
        .filter(|f| f.layout.id.starts_with(prefix))
        .collect();

    let full = preset.spread_with_bleed();
    let k = f64::from(CELL_W) / full.w;
    let cell_h = (full.h * k).round() as u32;
    let rows = (fits.len() as u32).div_ceil(COLUMNS).max(1);
    let width = COLUMNS * (CELL_W + PAD) + PAD;
    let height = rows * (cell_h + PAD + LABEL) + PAD;
    let mut img = RgbImage::from_pixel(width, height, Rgb([30, 30, 30]));
    let paper = match &tokens.background {
        Background::Color { color } | Background::Texture { color, .. } => hex(color),
        _ => Rgb([240, 240, 240]),
    };
    let b = preset.bleed_mm;
    for (i, fit) in fits.iter().enumerate() {
        let (col, row) = (i as u32 % COLUMNS, i as u32 / COLUMNS);
        let x0 = PAD + col * (CELL_W + PAD);
        let y0 = PAD + row * (cell_h + PAD + LABEL) + LABEL;
        digits(&mut img, x0, y0 - LABEL + 2, i + 1);
        let to_px = |x: f64, y: f64| (f64::from(x0) + (x + b) * k, f64::from(y0) + (y + b) * k);
        fill(
            &mut img,
            to_px(-b, -b),
            to_px(full.w - b, full.h - b),
            Rgb([70, 70, 70]),
        );
        let s = preset.spread();
        fill(&mut img, to_px(0.0, 0.0), to_px(s.w, s.h), paper);
        for slot in &fit.slots {
            let r = slot.rect;
            let color = if slot.role == Role::Hero {
                Rgb([214, 168, 70])
            } else {
                Rgb([122, 146, 168])
            };
            // A dark edge, so photos that touch or overlap stay apart.
            let (x0, y0) = to_px(r.x, r.y);
            let (x1, y1) = to_px(r.x + r.w, r.y + r.h);
            fill(&mut img, (x0, y0), (x1, y1), Rgb([30, 30, 30]));
            fill(&mut img, (x0 + 1.0, y0 + 1.0), (x1 - 1.0, y1 - 1.0), color);
        }
        if let Some(fold) = preset.fold_x() {
            fill(
                &mut img,
                to_px(fold, -b),
                to_px(fold, s.h + b),
                Rgb([200, 60, 50]),
            );
        }
        println!(
            "{:>3} {:<22} {}",
            i + 1,
            fit.layout.id,
            album_layout::signature(&fit.slots)
        );
    }
    img.save(out).expect("the sheet saves");
    println!("{} layouts for {preset_id} in {style}: {out}", fits.len());
}

/// Fills from one corner to the other, at least one pixel wide.
fn fill(img: &mut RgbImage, (x0, y0): (f64, f64), (x1, y1): (f64, f64), c: Rgb<u8>) {
    let (w, h) = img.dimensions();
    let xa = x0.round().max(0.0) as u32;
    let ya = y0.round().max(0.0) as u32;
    let xb = (x1.round() as u32).max(xa + 1).min(w);
    let yb = (y1.round() as u32).max(ya + 1).min(h);
    for y in ya..yb {
        for x in xa..xb {
            img.put_pixel(x, y, c);
        }
    }
}

fn hex(s: &str) -> Rgb<u8> {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0xF0F0F0);
    Rgb([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

/// The number in a 3 × 5 pixel font, drawn at 2 ×.
fn digits(img: &mut RgbImage, x: u32, y: u32, n: usize) {
    const FONT: [u16; 10] = [
        0b111_101_101_101_111,
        0b010_110_010_010_111,
        0b111_001_111_100_111,
        0b111_001_111_001_111,
        0b101_101_111_001_001,
        0b111_100_111_001_111,
        0b111_100_111_101_111,
        0b111_001_010_010_010,
        0b111_101_111_101_111,
        0b111_101_111_001_111,
    ];
    for (i, ch) in n.to_string().bytes().enumerate() {
        let bits = FONT[usize::from(ch - b'0')];
        for row in 0..5u32 {
            for col in 0..3u32 {
                if bits >> (14 - (row * 3 + col)) & 1 == 1 {
                    let px = x + i as u32 * 8 + col * 2;
                    let py = y + row * 2;
                    let f = |a: u32| f64::from(a);
                    fill(
                        img,
                        (f(px), f(py)),
                        (f(px + 2), f(py + 2)),
                        Rgb([230, 230, 230]),
                    );
                }
            }
        }
    }
}
