//! Print presets: the size, binding and print settings an album is designed for. Built-ins are
//! generic (no lab names) and ship in `assets/presets/builtin.json`; users add their own.
//! All lengths are millimetres; `unit` only says how to show them.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::{DocError, Result};

const BUILTIN_JSON: &str = include_str!("../../../assets/presets/builtin.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub group: PresetGroup,
    pub binding: Binding,
    /// One page, trimmed.
    pub page: Size,
    /// 2 for facing pages (books, sheets folding in the middle), 1 for single pages.
    pub pages_per_spread: u8,
    pub bleed_mm: f64,
    /// Keep text and faces this far inside the trim.
    pub safe_mm: f64,
    /// Keep important content this far from the fold, on each side.
    pub gutter_mm: f64,
    pub dpi: u32,
    pub color: ColorSpace,
    pub file: FileFormat,
    /// Export file names: `{album}`, `{spread}` or `{page}`, with an optional width (`{spread:02}`).
    pub naming: String,
    pub unit: Unit,
    /// The fewest spreads the print allows (a lab's limit), if it has one. Preflight warns.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_spreads: Option<u32>,
    /// The most spreads the print allows, if it has a limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_spreads: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct Size {
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PresetGroup {
    Square,
    Portrait,
    Landscape,
    /// A-series paper sizes.
    Paper,
    /// Indian sheet albums (12×36 and friends).
    Sheet,
    Magazine,
    /// Made by the user.
    Custom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Binding {
    /// Thick pages that open flat; photos may cross the fold.
    Layflat,
    /// Mounted prints on board, flat but with a visible fold.
    FlushMount,
    /// Printed and bound like a book; the fold eats into the spread.
    PressBook,
    /// One printed sheet per spread, folded in the middle.
    Sheet,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ColorSpace {
    Srgb,
    AdobeRgb,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FileFormat {
    Jpeg { quality: u8 },
    Tiff,
    Pdf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Unit {
    In,
    Mm,
    Cm,
}

static BUILTIN: LazyLock<Vec<Preset>> = LazyLock::new(|| {
    serde_json::from_str(BUILTIN_JSON).expect("assets/presets/builtin.json is valid (tested)")
});

/// The presets that ship with PixAlbum.
pub fn builtin_presets() -> &'static [Preset] {
    &BUILTIN
}

impl Preset {
    /// Width and height of a spread's trim box.
    pub fn spread(&self) -> Size {
        Size {
            w: self.page.w * f64::from(self.pages_per_spread),
            h: self.page.h,
        }
    }

    /// The spread with bleed on every side: what gets printed before trimming.
    pub fn spread_with_bleed(&self) -> Size {
        let s = self.spread();
        Size {
            w: s.w + 2.0 * self.bleed_mm,
            h: s.h + 2.0 * self.bleed_mm,
        }
    }

    /// Where the fold is, across the spread, or `None` for single pages.
    pub fn fold_x(&self) -> Option<f64> {
        (self.pages_per_spread == 2).then_some(self.page.w)
    }

    /// The spread in pixels at the preset's DPI, with bleed.
    pub fn pixels(&self) -> (u32, u32) {
        let s = self.spread_with_bleed();
        let px = |mm: f64| (mm / 25.4 * f64::from(self.dpi)).round() as u32;
        (px(s.w), px(s.h))
    }

    /// Rejects sizes and settings no print could have.
    pub fn check(&self) -> Result<()> {
        let bad = |what: &str| Err(DocError::Invalid(format!("Preset {}: {what}", self.name)));
        let in_range = |v: f64, lo: f64, hi: f64| v.is_finite() && (lo..=hi).contains(&v);
        if self.id.trim().is_empty() || self.name.trim().is_empty() {
            return bad("needs an id and a name");
        }
        if !in_range(self.page.w, 25.0, 1500.0) || !in_range(self.page.h, 25.0, 1500.0) {
            return bad("pages are 25 to 1,500 mm on each side");
        }
        if !matches!(self.pages_per_spread, 1 | 2) {
            return bad("a spread has 1 or 2 pages");
        }
        if !in_range(self.bleed_mm, 0.0, 25.0) {
            return bad("bleed is 0 to 25 mm");
        }
        let short = self.page.w.min(self.page.h) / 2.0;
        if !in_range(self.safe_mm, 0.0, short) || !in_range(self.gutter_mm, 0.0, short) {
            return bad("the safe area and gutter must leave room on the page");
        }
        if !(72..=1200).contains(&self.dpi) {
            return bad("resolution is 72 to 1,200 DPI");
        }
        if let FileFormat::Jpeg { quality } = self.file
            && !(50..=100).contains(&quality)
        {
            return bad("JPEG quality is 50 to 100");
        }
        let limit_ok = |n: Option<u32>| n.is_none_or(|n| (1..=1000).contains(&n));
        let (lo, hi) = (self.min_spreads, self.max_spreads);
        if !limit_ok(lo) || !limit_ok(hi) || lo.zip(hi).is_some_and(|(lo, hi)| lo > hi) {
            return bad("spread limits are 1 to 1,000, the fewest no more than the most");
        }
        if !(self.naming.contains("{spread") || self.naming.contains("{page")) {
            return bad("file names need {spread} or {page}, so each file gets its own name");
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "preset_tests.rs"]
mod tests;
