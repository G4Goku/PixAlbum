//! The look of an album design: how each photo is shown (pale, black and white, faded, white
//! edge), the page colour, and the colour blocks, line boxes and word places among the photos.
//! Colours are roles, filled in from the spread's photos or the style (`Palette`). Lengths are
//! shares of the spread's height, so a design keeps its look at any size.

use album_doc::{Background, Fade, MaskShape, TextAlign};
use serde::{Deserialize, Serialize};

use crate::color::{hex, luminance, mix, rgb};
use crate::style::Tokens;

/// A colour by what it does on the spread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tone {
    /// The page's own colour.
    Paper,
    /// A pale tint.
    Soft,
    /// The colour that stands out.
    Accent,
    /// Its dark shade.
    Deep,
    /// The style's text colour.
    Ink,
    Black,
    White,
}

/// How a design shows one of its photos. Everything left out is plain.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SlotLook {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mono: bool,
    /// A white edge this wide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f64>,
    /// A radius for each corner (top left, top right, bottom right, bottom left).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corners: Option<[f64; 4]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade: Option<Fade>,
    #[serde(default, skip_serializing_if = "MaskShape::is_rect")]
    pub shape: MaskShape,
}

/// Something a design places among its photos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Decor {
    /// Left, top, width, height, as a free slot's.
    pub at: [f64; 4],
    /// How many of the design's photos lie under it.
    pub over: usize,
    pub item: Item,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum Item {
    /// A filled rectangle; one very thin is a line.
    Block {
        tone: Tone,
        #[serde(default = "whole", skip_serializing_if = "is_whole")]
        opacity: f64,
        #[serde(default, skip_serializing_if = "is_zero")]
        radius: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        corners: Option<[f64; 4]>,
        /// A soft shade, as behind words on a photo.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fade: Option<Fade>,
    },
    /// A line round the rectangle.
    Outline {
        tone: Tone,
        weight: f64,
        #[serde(default, skip_serializing_if = "is_zero")]
        radius: f64,
    },
    /// A place for words, holding sample words until the user types over them.
    Words {
        sample: String,
        face: Face,
        /// The letters' size.
        size: f64,
        tone: Tone,
        #[serde(default)]
        align: Align,
        /// Set on their side: reading up (-90) or down (90).
        #[serde(default, skip_serializing_if = "is_zero")]
        turn: f64,
    },
}

/// Which of the style's fonts words are set in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Face {
    Title,
    Body,
    Script,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Align {
    Left,
    #[default]
    Center,
    Right,
}

impl From<Align> for TextAlign {
    fn from(a: Align) -> Self {
        match a {
            Align::Left => TextAlign::Left,
            Align::Center => TextAlign::Center,
            Align::Right => TextAlign::Right,
        }
    }
}

fn whole() -> f64 {
    1.0
}

fn is_whole(v: &f64) -> bool {
    *v == 1.0
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

fn share(v: f64, most: f64) -> bool {
    v.is_finite() && (0.0..=most).contains(&v)
}

/// A corner may be as round as the page is high.
fn corners_fit(corners: Option<[f64; 4]>) -> bool {
    corners.into_iter().flatten().all(|v| share(v, 1.0))
}

fn fade_fits(fade: Option<Fade>) -> bool {
    fade.is_none_or(|f| f.size >= Fade::MIN && f.size <= 1.0)
}

impl SlotLook {
    /// What is wrong with it, if anything is.
    pub(crate) fn problem(&self) -> Option<&'static str> {
        let ok = self.opacity.is_none_or(|v| v > 0.0 && share(v, 1.0))
            && self.edge.is_none_or(|v| share(v, 0.1))
            && self.radius.is_none_or(|v| share(v, 0.5))
            && corners_fit(self.corners)
            && fade_fits(self.fade);
        (!ok).then_some("a photo's look is out of range")
    }
}

impl Decor {
    pub(crate) fn problem(&self, photos: usize) -> Option<&'static str> {
        if self.over > photos {
            return Some("a decoration lies over more photos than there are");
        }
        let [x, y, w, h] = self.at;
        if ![x, y, w, h].iter().all(|v| v.is_finite())
            || w <= 0.0
            || h <= 0.0
            || x < -0.2
            || y < -0.2
            || x + w > 1.2
            || y + h > 1.2
        {
            return Some("a decoration lies outside the page");
        }
        let ok = match &self.item {
            Item::Block {
                opacity,
                radius,
                corners,
                fade,
                ..
            } => {
                *opacity > 0.0
                    && share(*opacity, 1.0)
                    && share(*radius, 0.5)
                    && corners_fit(*corners)
                    && fade_fits(*fade)
            }
            Item::Outline { weight, radius, .. } => {
                *weight > 0.0 && share(*weight, 0.05) && share(*radius, 0.5)
            }
            Item::Words {
                sample, size, turn, ..
            } => {
                !sample.trim().is_empty()
                    && *size > 0.0
                    && share(*size, 0.5)
                    && [0.0, 90.0, -90.0].contains(turn)
            }
        };
        (!ok).then_some("a decoration is out of range")
    }
}

/// The colours a design's roles stand for, as `#RRGGBB`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub paper: String,
    pub soft: String,
    pub accent: String,
    pub deep: String,
    pub ink: String,
}

impl Palette {
    /// The style's own colours, for a spread with no photos to take them from.
    pub fn of_style(tokens: &Tokens) -> Self {
        let paper = base_color(&tokens.background);
        let ink = tokens.text_color.as_str();
        // The line colour is a style's quiet accent; without one, halfway from ink to paper.
        let accent = match &tokens.border {
            Some(b) => rgb(&b.color),
            None => mix(rgb(ink), rgb(paper), 0.45),
        };
        // Soft is pale and deep is dark in a style of dark pages and light words too.
        let (light, dark) = if luminance(rgb(paper)) >= luminance(rgb(ink)) {
            (rgb(paper), rgb(ink))
        } else {
            (mix(rgb(ink), [1.0; 3], 0.85), rgb(paper))
        };
        Self {
            paper: paper.to_owned(),
            soft: hex(mix(accent, light, 0.7)),
            accent: hex(accent),
            deep: hex(mix(accent, dark, 0.75)),
            ink: ink.to_owned(),
        }
    }

    pub fn color(&self, tone: Tone) -> &str {
        match tone {
            Tone::Paper => &self.paper,
            Tone::Soft => &self.soft,
            Tone::Accent => &self.accent,
            Tone::Deep => &self.deep,
            Tone::Ink => &self.ink,
            Tone::Black => "#000000",
            Tone::White => "#FFFFFF",
        }
    }
}

/// The flat colour a page mostly is.
pub(crate) fn base_color(b: &Background) -> &str {
    match b {
        Background::Color { color }
        | Background::Image { color, .. }
        | Background::Texture { color, .. } => color,
        Background::Gradient { from, .. } => from,
    }
}
