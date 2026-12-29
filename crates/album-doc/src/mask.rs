//! Masks on photo frames (a shape, a gradient fade, a brush edge) and blend modes on every
//! element. Both are left out of the file when unset, so documents without them read and write
//! as before.

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::element::within;
use crate::error::Result;

/// How a photo frame is cut: its shape, an optional fade and an optional brush edge.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FrameMask {
    #[serde(default, skip_serializing_if = "MaskShape::is_rect")]
    pub shape: MaskShape,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade: Option<Fade>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brush: Option<Brush>,
}

impl FrameMask {
    /// No cut at all: the same as no mask.
    pub fn is_plain(&self) -> bool {
        self.shape.is_rect() && self.fade.is_none() && self.brush.is_none()
    }

    /// A fade or a brush edge: the frame draws no border and casts no shadow.
    pub fn is_soft(&self) -> bool {
        self.fade.is_some() || self.brush.is_some()
    }

    pub(crate) fn check(&self) -> Result<()> {
        if let Some(f) = &self.fade {
            f.check()?;
        }
        if let Some(b) = &self.brush {
            within("Brush size", b.size, Fade::MIN, 1.0)?;
        }
        Ok(())
    }
}

/// A dry-brush edge: ragged, with streaks along the edge and small gaps near it, eating into
/// the frame over `size` times half its shorter side. The pattern follows the element id.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Brush {
    pub size: f64,
}

/// The outline a photo frame is cut to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum MaskShape {
    /// The frame itself, with its rounded corners.
    #[default]
    Rect,
    /// An ellipse filling the frame.
    Oval,
    /// The largest circle centred in the frame.
    Circle,
    /// A rectangle whose top is a half circle as wide as the frame (at most its height).
    Arch,
    /// A rectangle whose left side bulges out in one long curve.
    RoundLeft,
    /// The same on the right side.
    RoundRight,
    /// Both sides bulge out.
    Lens,
    /// The top edge falls from the left corner to the bottom right one in a wave.
    Wave,
}

impl MaskShape {
    pub fn is_rect(&self) -> bool {
        *self == MaskShape::Rect
    }

    pub const ALL: [MaskShape; 8] = [
        Self::Rect,
        Self::Oval,
        Self::Circle,
        Self::Arch,
        Self::RoundLeft,
        Self::RoundRight,
        Self::Lens,
        Self::Wave,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Self::Rect => "rect",
            Self::Oval => "oval",
            Self::Circle => "circle",
            Self::Arch => "arch",
            Self::RoundLeft => "round-left",
            Self::RoundRight => "round-right",
            Self::Lens => "lens",
            Self::Wave => "wave",
        }
    }
}

/// The content of a frame or shape fades to transparent toward `edge`. One side fades over
/// `size` times the width (left, right) or height (top, bottom); two opposite sides over `size`
/// times half of it each; `Edges` fades all four sides over `size` times half the shorter side.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Fade {
    pub edge: FadeEdge,
    pub size: f64,
}

impl Fade {
    /// The smallest fade, as a share of the frame.
    pub const MIN: f64 = 0.05;

    pub(crate) fn check(&self) -> Result<()> {
        within("Fade size", self.size, Fade::MIN, 1.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum FadeEdge {
    Left,
    Right,
    Top,
    Bottom,
    Edges,
    /// Left and right together.
    Sides,
    /// Top and bottom together.
    Ends,
}

impl FadeEdge {
    pub const ALL: [FadeEdge; 7] = [
        Self::Left,
        Self::Right,
        Self::Top,
        Self::Bottom,
        Self::Edges,
        Self::Sides,
        Self::Ends,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Edges => "edges",
            Self::Sides => "sides",
            Self::Ends => "ends",
        }
    }
}

/// How an element mixes with what is under it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Blend {
    #[default]
    Normal,
    Multiply,
    Screen,
    Overlay,
    SoftLight,
    Darken,
    Lighten,
}

impl Blend {
    pub fn is_normal(&self) -> bool {
        *self == Blend::Normal
    }

    pub const ALL: [Blend; 7] = [
        Self::Normal,
        Self::Multiply,
        Self::Screen,
        Self::Overlay,
        Self::SoftLight,
        Self::Darken,
        Self::Lighten,
    ];

    /// The word Claude uses: `soft-light`, `multiply`, ….
    pub fn word(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Multiply => "multiply",
            Self::Screen => "screen",
            Self::Overlay => "overlay",
            Self::SoftLight => "soft-light",
            Self::Darken => "darken",
            Self::Lighten => "lighten",
        }
    }
}

#[cfg(test)]
#[path = "mask_tests.rs"]
mod tests;
