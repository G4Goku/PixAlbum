//! Looks: colour grades as 3D LUTs (`.cube` files), applied by the adjustment shader. The
//! built-in looks are our own, written by `examples/make_looks.rs` into `assets/looks/`.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use serde::Deserialize;

use crate::error::{DocError, Result};

/// Smallest and largest `LUT_3D_SIZE` read.
pub const LUT_SIZES: std::ops::RangeInclusive<usize> = 2..=64;

/// A 3D LUT on sRGB-encoded colour, 0..1 in and out.
#[derive(Debug, Clone, PartialEq)]
pub struct Lut {
    /// Points along each axis.
    pub size: usize,
    /// `size³` RGB triples; red changes fastest, then green, then blue (the `.cube` order).
    pub rgb: Vec<f32>,
}

impl Lut {
    /// The colour at grid point (r, g, b).
    pub fn at(&self, r: usize, g: usize, b: usize) -> [f32; 3] {
        let i = 3 * (r + self.size * (g + self.size * b));
        [self.rgb[i], self.rgb[i + 1], self.rgb[i + 2]]
    }
}

/// Reads a `.cube` file: `LUT_3D_SIZE`, optional `TITLE` and `DOMAIN_MIN`/`DOMAIN_MAX` (0..1
/// only), comments, then the table.
pub fn parse_cube(text: &str) -> Result<Lut> {
    let mut size = None;
    let mut rgb = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.split_whitespace();
        let first = words.next().unwrap_or_default();
        match first {
            "TITLE" => {}
            "LUT_1D_SIZE" => return bad("1D LUTs are not looks: use a 3D .cube file."),
            "LUT_3D_SIZE" => {
                let s = words.next().and_then(|w| w.parse::<usize>().ok());
                match s {
                    Some(s) if LUT_SIZES.contains(&s) => size = Some(s),
                    _ => {
                        return bad(format!(
                            "LUT_3D_SIZE must be from {} to {}.",
                            LUT_SIZES.start(),
                            LUT_SIZES.end()
                        ));
                    }
                }
            }
            "DOMAIN_MIN" | "DOMAIN_MAX" => {
                let want = if first == "DOMAIN_MIN" { 0.0 } else { 1.0 };
                let values: Vec<f32> = words.filter_map(|w| w.parse().ok()).collect();
                if values.len() != 3 || values.iter().any(|&v| v != want) {
                    return bad("Only LUTs over 0 to 1 can be read.");
                }
            }
            _ => {
                let values: Vec<f32> = line
                    .split_whitespace()
                    .map(|w| w.parse::<f32>())
                    .collect::<std::result::Result<_, _>>()
                    .map_err(|_| invalid(format!("Line {} is not a colour.", n + 1)))?;
                if values.len() != 3 || values.iter().any(|v| !v.is_finite()) {
                    return bad(format!("Line {} is not a colour.", n + 1));
                }
                rgb.extend(values);
            }
        }
    }
    let size = size.ok_or_else(|| invalid("The file has no LUT_3D_SIZE."))?;
    let want = size * size * size;
    if rgb.len() != want * 3 {
        return bad(format!(
            "A {size}³ LUT has {want} colours; the file has {}.",
            rgb.len() / 3
        ));
    }
    Ok(Lut { size, rgb })
}

/// A built-in look's id and name.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LookInfo {
    pub id: String,
    pub name: String,
}

const INDEX: &str = include_str!("../../../assets/looks/looks.json");
const FILES: [(&str, &str); 6] = [
    (
        "warm-film",
        include_str!("../../../assets/looks/warm-film.cube"),
    ),
    (
        "soft-matte",
        include_str!("../../../assets/looks/soft-matte.cube"),
    ),
    (
        "golden-hour",
        include_str!("../../../assets/looks/golden-hour.cube"),
    ),
    (
        "cool-fade",
        include_str!("../../../assets/looks/cool-fade.cube"),
    ),
    (
        "rich-contrast",
        include_str!("../../../assets/looks/rich-contrast.cube"),
    ),
    ("sepia", include_str!("../../../assets/looks/sepia.cube")),
];

/// The built-in looks, in the order the editor shows them.
pub fn builtin_looks() -> &'static [LookInfo] {
    static LOOKS: OnceLock<Vec<LookInfo>> = OnceLock::new();
    LOOKS.get_or_init(|| serde_json::from_str(INDEX).expect("looks.json reads"))
}

/// A built-in look's LUT, read once.
pub fn builtin_lut(id: &str) -> Option<Arc<Lut>> {
    static LUTS: OnceLock<HashMap<&'static str, Arc<Lut>>> = OnceLock::new();
    LUTS.get_or_init(|| {
        FILES
            .iter()
            .map(|(id, text)| {
                (
                    *id,
                    Arc::new(parse_cube(text).expect("built-in look reads")),
                )
            })
            .collect()
    })
    .get(id)
    .cloned()
}

/// Look ids are short slugs: a–z, 0–9 and `-`.
pub fn check_look_id(id: &str) -> Result<()> {
    let ok = !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if ok {
        Ok(())
    } else {
        bad("A look id is up to 64 letters a–z, digits and dashes.")
    }
}

fn invalid(message: impl Into<String>) -> DocError {
    DocError::Invalid(message.into())
}

fn bad<T>(message: impl Into<String>) -> Result<T> {
    Err(invalid(message))
}

#[cfg(test)]
#[path = "look_tests.rs"]
mod tests;
