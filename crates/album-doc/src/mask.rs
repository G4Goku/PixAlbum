//! Masks on photo frames (a shape, a gradient fade) and blend modes on every element. Both are
//! left out of the file when unset, so documents without them read and write as before.

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::element::within;
use crate::error::Result;

/// How a photo frame is cut: its shape and an optional fade.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FrameMask {
    #[serde(default, skip_serializing_if = "MaskShape::is_rect")]
    pub shape: MaskShape,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade: Option<Fade>,
}

impl FrameMask {
    /// No cut at all: the same as no mask.
    pub fn is_plain(&self) -> bool {
        self.shape.is_rect() && self.fade.is_none()
    }

    pub(crate) fn check(&self) -> Result<()> {
        if let Some(f) = &self.fade {
            within("Fade size", f.size, Fade::MIN, 1.0)?;
        }
        Ok(())
    }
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
}

impl MaskShape {
    pub fn is_rect(&self) -> bool {
        *self == MaskShape::Rect
    }

    pub const ALL: [MaskShape; 4] = [Self::Rect, Self::Oval, Self::Circle, Self::Arch];

    pub fn word(self) -> &'static str {
        match self {
            Self::Rect => "rect",
            Self::Oval => "oval",
            Self::Circle => "circle",
            Self::Arch => "arch",
        }
    }
}

/// The frame's content fades to transparent toward `edge`. One side fades over `size` times
/// the frame's width (left, right) or height (top, bottom); `Edges` fades all four sides over
/// `size` times half the shorter side.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Fade {
    pub edge: FadeEdge,
    pub size: f64,
}

impl Fade {
    /// The smallest fade, as a share of the frame.
    pub const MIN: f64 = 0.05;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum FadeEdge {
    Left,
    Right,
    Top,
    Bottom,
    Edges,
}

impl FadeEdge {
    pub const ALL: [FadeEdge; 5] = [
        Self::Left,
        Self::Right,
        Self::Top,
        Self::Bottom,
        Self::Edges,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Edges => "edges",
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
