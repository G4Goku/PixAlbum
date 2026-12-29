//! Style tokens: what a style family looks like, read from `assets/styles.json`. Lengths are for a
//! 12-inch (304.8 mm) short page side and scale with the page, so a 6 × 6 book is not all margin.
//! Styles without tokens yet use Minimal Classic's.

use std::sync::LazyLock;

use album_doc::{Background, Preset, Shadow, Stroke};
use serde::Deserialize;

/// The family whose tokens stand in for styles that have none yet.
pub const FALLBACK: &str = "minimal-classic";

const STYLES_JSON: &str = include_str!("../../../assets/styles.json");

/// Lengths are for a page whose short side is this long.
const BASE_SIDE_MM: f64 = 304.8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Density {
    /// 2–3 photos a spread.
    Airy,
    /// 4–6.
    Balanced,
    /// 7–10.
    Dense,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Tokens {
    pub gap_mm: f64,
    pub margin_mm: f64,
    pub background: Background,
    #[serde(default)]
    pub border: Option<Stroke>,
    #[serde(default)]
    pub radius_mm: f64,
    #[serde(default)]
    pub shadow: Option<Shadow>,
    pub title_font: String,
    pub body_font: String,
    pub text_color: String,
    /// How much it likes photos off the edge: 0 never, 1 whenever a layout offers it.
    pub bleed: f64,
    /// Its usual pacing.
    pub density: Density,
    /// The most photos it puts on one page.
    pub max_per_page: usize,
}

#[derive(Debug, Deserialize)]
struct Entry {
    id: String,
    #[serde(default)]
    tokens: Option<Tokens>,
}

static STYLES: LazyLock<Vec<(String, Tokens)>> = LazyLock::new(|| {
    let entries: Vec<Entry> =
        serde_json::from_str(STYLES_JSON).expect("assets/styles.json is valid (tested)");
    entries
        .into_iter()
        .filter_map(|e| Some((e.id, e.tokens?)))
        .collect()
});

/// Style families that have tokens of their own, in catalogue order.
pub fn styles_with_tokens() -> impl Iterator<Item = &'static str> {
    STYLES.iter().map(|(id, _)| id.as_str())
}

/// The style's tokens at their base size, or Minimal Classic's when it has none.
pub fn tokens(style: &str) -> &'static Tokens {
    let find = |id: &str| STYLES.iter().find(|(s, _)| s == id).map(|(_, t)| t);
    find(style)
        .or_else(|| find(FALLBACK))
        .expect("Minimal Classic has tokens (tested)")
}

/// The style's tokens sized for the preset's pages.
pub fn tokens_for(style: &str, preset: &Preset) -> Tokens {
    tokens(style).scaled(scale(preset))
}

/// How much to shrink or grow lengths for this page size.
pub fn scale(preset: &Preset) -> f64 {
    (preset.page.w.min(preset.page.h) / BASE_SIDE_MM).clamp(0.6, 1.3)
}

impl Tokens {
    pub fn scaled(&self, k: f64) -> Tokens {
        let mm = |v: f64| (v * k * 100.0).round() / 100.0;
        Tokens {
            gap_mm: mm(self.gap_mm),
            margin_mm: mm(self.margin_mm),
            radius_mm: mm(self.radius_mm),
            border: self.border.as_ref().map(|b| Stroke {
                width_mm: mm(b.width_mm),
                color: b.color.clone(),
            }),
            shadow: self.shadow.as_ref().map(|s| Shadow {
                dx_mm: mm(s.dx_mm),
                dy_mm: mm(s.dy_mm),
                blur_mm: mm(s.blur_mm),
                ..s.clone()
            }),
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use album_doc::{Crop, Element, PhotoFrame, Rect, builtin_presets, fonts};

    use super::*;

    #[test]
    fn the_six_styles_have_tokens() {
        let ids: Vec<_> = styles_with_tokens().collect();
        assert_eq!(
            ids,
            [
                "minimal-classic",
                "editorial",
                "fine-art",
                "royal-heritage",
                "modern-bold",
                "kids-playful"
            ]
        );
    }

    #[test]
    fn others_fall_back_to_minimal_classic() {
        assert_eq!(tokens("cinematic"), tokens(FALLBACK));
        assert_eq!(tokens("no-such-style"), tokens(FALLBACK));
        assert_ne!(tokens("modern-bold"), tokens(FALLBACK));
    }

    #[test]
    fn tokens_make_valid_elements_on_every_preset() {
        for style in styles_with_tokens() {
            let base = tokens(style);
            assert!(
                fonts().family(&base.title_font).is_some(),
                "{style} title font"
            );
            assert!(
                fonts().family(&base.body_font).is_some(),
                "{style} body font"
            );
            base.background
                .check()
                .unwrap_or_else(|e| panic!("{style}: {e}"));
            assert!((0.0..=1.0).contains(&base.bleed), "{style} bleed");
            assert!((1..=9).contains(&base.max_per_page), "{style} max per page");
            for preset in builtin_presets() {
                let t = tokens_for(style, preset);
                assert!(t.gap_mm >= 0.0 && t.margin_mm >= 0.0);
                let frame = Element::Photo(PhotoFrame {
                    id: 1,
                    rect: Rect {
                        x: 10.0,
                        y: 10.0,
                        w: 50.0,
                        h: 40.0,
                    },
                    rotation: 0.0,
                    photo: None,
                    crop: Crop::default(),
                    border: t.border.clone(),
                    radius_mm: t.radius_mm,
                    corners_mm: None,
                    opacity: 1.0,
                    shadow: t.shadow.clone(),
                    locked: false,
                    hidden: false,
                    group: None,
                    adjust: None,
                    mask: None,
                    blend: Default::default(),
                });
                frame
                    .check()
                    .unwrap_or_else(|e| panic!("{style} on {}: {e}", preset.id));
            }
        }
    }

    #[test]
    fn lengths_follow_the_page_size() {
        let base = tokens("minimal-classic");
        let small = base.scaled(0.6);
        assert!((small.margin_mm - base.margin_mm * 0.6).abs() < 0.01);
        let presets = builtin_presets();
        let k = |id: &str| scale(presets.iter().find(|p| p.id == id).unwrap());
        assert!(k("square-6") < k("sheet-12x36"));
        assert_eq!(k("sheet-12x36"), 1.0);
    }
}
