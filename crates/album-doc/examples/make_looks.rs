//! Writes PixAlbum's built-in looks to `assets/looks/`: one 17³ `.cube` file each, plus
//! `looks.json` with their ids and names. The looks are our own: plain functions on
//! sRGB-encoded colour below, so both renderers read the same committed text.
//!
//! `cargo run -p album-doc --example make_looks`

use std::fmt::Write as _;
use std::path::Path;

const SIZE: usize = 17;

type Rgb = [f64; 3];

struct Look {
    id: &'static str,
    name: &'static str,
    grade: fn(Rgb) -> Rgb,
}

const LOOKS: [Look; 6] = [
    Look {
        id: "warm-film",
        name: "Warm film",
        grade: warm_film,
    },
    Look {
        id: "soft-matte",
        name: "Soft matte",
        grade: soft_matte,
    },
    Look {
        id: "golden-hour",
        name: "Golden hour",
        grade: golden_hour,
    },
    Look {
        id: "cool-fade",
        name: "Cool fade",
        grade: cool_fade,
    },
    Look {
        id: "rich-contrast",
        name: "Rich contrast",
        grade: rich_contrast,
    },
    Look {
        id: "sepia",
        name: "Sepia",
        grade: sepia,
    },
];

fn luma(c: Rgb) -> f64 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn saturate(c: Rgb, s: f64) -> Rgb {
    let l = luma(c);
    c.map(|v| l + (v - l) * s)
}

fn smoothstep(lo: f64, hi: f64, x: f64) -> f64 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Blacks lifted to `floor`, whites lowered to `ceiling`.
fn fade(c: Rgb, floor: f64, ceiling: f64) -> Rgb {
    c.map(|v| floor + v * (ceiling - floor))
}

/// Lifted blacks, softened highlights, warm highlights, a touch less colour.
fn warm_film(c: Rgb) -> Rgb {
    let c = fade(c, 0.04, 0.96);
    let w = smoothstep(0.35, 1.0, luma(c));
    let c = [
        c[0] + 0.045 * w,
        c[1] + 0.01 * w,
        c[2] - 0.05 * w + 0.015 * (1.0 - w),
    ];
    saturate(c, 0.92)
}

/// Faded blacks and whites, low contrast, less colour.
fn soft_matte(c: Rgb) -> Rgb {
    let c = fade(c, 0.08, 0.94).map(|v| 0.5 + (v - 0.5) * 0.9);
    saturate(c, 0.85)
}

/// Warm, golden mids and highlights, a little more colour.
fn golden_hour(c: Rgb) -> Rgb {
    let m = smoothstep(0.15, 0.9, luma(c));
    let c = [c[0] + 0.07 * m, c[1] + 0.03 * m, c[2] - 0.08 * m];
    saturate(c, 1.1)
}

/// Blue shadows, faded blacks, less colour.
fn cool_fade(c: Rgb) -> Rgb {
    let s = 1.0 - smoothstep(0.0, 0.55, luma(c));
    let c = [c[0] - 0.02 * s, c[1] + 0.005 * s, c[2] + 0.07 * s];
    saturate(fade(c, 0.06, 0.97), 0.8)
}

/// An S-curve, deeper shadows, more colour.
fn rich_contrast(c: Rgb) -> Rgb {
    let c = c.map(|v| {
        let v = v.clamp(0.0, 1.0);
        (v + 0.6 * v * (1.0 - v) * (2.0 * v - 1.0)).powf(1.08)
    });
    saturate(c, 1.15)
}

/// Brown-toned black and white: the tint is strongest in the mids, so black and white stay.
fn sepia(c: Rgb) -> Rgb {
    let l = luma(c);
    let mid = 4.0 * l * (1.0 - l);
    [l + 0.09 * mid, l + 0.015 * mid, l - 0.09 * mid]
}

fn cube(look: &Look) -> String {
    let mut out = String::new();
    writeln!(out, "TITLE \"{}\"", look.name).unwrap();
    writeln!(
        out,
        "# PixAlbum built-in look, made by crates/album-doc/examples/make_looks.rs"
    )
    .unwrap();
    writeln!(out, "LUT_3D_SIZE {SIZE}").unwrap();
    let step = |i: usize| i as f64 / (SIZE - 1) as f64;
    for b in 0..SIZE {
        for g in 0..SIZE {
            for r in 0..SIZE {
                let [x, y, z] =
                    (look.grade)([step(r), step(g), step(b)]).map(|v| v.clamp(0.0, 1.0));
                writeln!(out, "{x:.4} {y:.4} {z:.4}").unwrap();
            }
        }
    }
    out
}

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/looks");
    std::fs::create_dir_all(&dir).unwrap();
    let mut index = Vec::new();
    for look in &LOOKS {
        std::fs::write(dir.join(format!("{}.cube", look.id)), cube(look)).unwrap();
        index.push(format!(
            "  {{ \"id\": \"{}\", \"name\": \"{}\" }}",
            look.id, look.name
        ));
    }
    let json = format!("[\n{}\n]\n", index.join(",\n"));
    std::fs::write(dir.join("looks.json"), json).unwrap();
    println!("wrote {} looks to {}", LOOKS.len(), dir.display());
}
