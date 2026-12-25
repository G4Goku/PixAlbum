//! What sits on a spread: photo frames, text boxes and shapes, plus the checks every edit runs
//! on them. Geometry is in millimetres from the top-left of the spread's trim box.
//!
//! Every element has the same "look" fields (opacity, shadow) and layer state (locked, hidden,
//! group). They are repeated per kind rather than flattened, so the JSON stays flat and the
//! generated TypeScript types stay simple.

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::adjust::Adjust;
use crate::error::{DocError, Result};
use crate::mask::{Blend, FrameMask};

/// Largest coordinate or size, in mm (a 1,500 mm page with room to drag things off it).
const MAX_MM: f64 = 10_000.0;
const MAX_TEXT: usize = 5_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Element {
    Photo(PhotoFrame),
    Text(TextBox),
    Shape(Shape),
}

/// A rectangle in millimetres, from the top-left of the spread's trim box.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PhotoFrame {
    pub id: u32,
    pub rect: Rect,
    /// Degrees, clockwise, about the centre.
    #[serde(default)]
    pub rotation: f64,
    /// Empty frames are placeholders.
    #[serde(default)]
    pub photo: Option<PhotoRef>,
    #[serde(default)]
    pub crop: Crop,
    /// Drawn inside the frame's edge.
    #[serde(default)]
    pub border: Option<Stroke>,
    #[serde(default)]
    pub radius_mm: f64,
    #[serde(default = "opaque")]
    pub opacity: f64,
    #[serde(default)]
    pub shadow: Option<Shadow>,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub hidden: bool,
    /// Elements with the same group move and select together.
    #[serde(default)]
    pub group: Option<u32>,
    /// Exposure, contrast, colour: left out of the file when there are none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adjust: Option<Adjust>,
    /// A shape and a fade: left out of the file when there are none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mask: Option<FrameMask>,
    /// How it mixes with what is under it: left out of the file when normal.
    #[serde(default, skip_serializing_if = "Blend::is_normal")]
    pub blend: Blend,
}

/// A catalog photo: its id in this project and its fingerprint, so it can be found again if the
/// catalog is rebuilt. An empty fingerprint is filled in by the app from the catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PhotoRef {
    pub id: u32,
    pub fp: String,
}

/// Which part of the upright photo shows: the centre (0–1 across and down) and the zoom
/// (1 = just fills the frame; below 1 the whole photo fits, with empty bands).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct Crop {
    pub cx: f64,
    pub cy: f64,
    pub zoom: f64,
}

impl Default for Crop {
    fn default() -> Self {
        Self {
            cx: 0.5,
            cy: 0.5,
            zoom: 1.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Stroke {
    pub width_mm: f64,
    pub color: String,
}

/// A soft drop shadow behind the element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Shadow {
    pub dx_mm: f64,
    pub dy_mm: f64,
    pub blur_mm: f64,
    pub color: String,
    pub opacity: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TextBox {
    pub id: u32,
    pub rect: Rect,
    #[serde(default)]
    pub rotation: f64,
    pub text: String,
    /// A family from the bundled fonts (`assets/fonts/fonts.json`).
    pub font: String,
    pub size_pt: f64,
    pub color: String,
    #[serde(default)]
    pub align: TextAlign,
    /// 400 regular, 700 bold.
    #[serde(default = "regular")]
    pub weight: u16,
    #[serde(default)]
    pub italic: bool,
    /// Line spacing as a multiple of the font size.
    #[serde(default = "single")]
    pub line_height: f64,
    /// Extra space between letters, in points.
    #[serde(default)]
    pub letter_spacing: f64,
    #[serde(default = "opaque")]
    pub opacity: f64,
    #[serde(default)]
    pub shadow: Option<Shadow>,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub group: Option<u32>,
    /// How it mixes with what is under it: left out of the file when normal.
    #[serde(default, skip_serializing_if = "Blend::is_normal")]
    pub blend: Blend,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Shape {
    pub id: u32,
    pub rect: Rect,
    #[serde(default)]
    pub rotation: f64,
    pub shape: ShapeKind,
    #[serde(default)]
    pub fill: Option<String>,
    #[serde(default)]
    pub stroke: Option<Stroke>,
    /// Corner radius of rectangles.
    #[serde(default)]
    pub radius_mm: f64,
    #[serde(default = "opaque")]
    pub opacity: f64,
    #[serde(default)]
    pub shadow: Option<Shadow>,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub group: Option<u32>,
    /// How it mixes with what is under it: left out of the file when normal.
    #[serde(default, skip_serializing_if = "Blend::is_normal")]
    pub blend: Blend,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ShapeKind {
    Rectangle,
    Ellipse,
    /// From the rect's left-middle to its right-middle; rotate it for other angles.
    Line,
}

fn opaque() -> f64 {
    1.0
}

fn regular() -> u16 {
    400
}

fn single() -> f64 {
    1.2
}

impl PhotoFrame {
    /// An empty frame with no border, shadow or rotation.
    pub fn new(id: u32, rect: Rect) -> Self {
        Self {
            id,
            rect,
            rotation: 0.0,
            photo: None,
            crop: Crop::default(),
            border: None,
            radius_mm: 0.0,
            opacity: 1.0,
            shadow: None,
            locked: false,
            hidden: false,
            group: None,
            adjust: None,
            mask: None,
            blend: Blend::Normal,
        }
    }
}

impl TextBox {
    /// Left-aligned regular text.
    pub fn new(id: u32, rect: Rect, text: &str, font: &str, size_pt: f64) -> Self {
        Self {
            id,
            rect,
            rotation: 0.0,
            text: text.into(),
            font: font.into(),
            size_pt,
            color: "#151417".into(),
            align: TextAlign::Left,
            weight: regular(),
            italic: false,
            line_height: single(),
            letter_spacing: 0.0,
            opacity: 1.0,
            shadow: None,
            locked: false,
            hidden: false,
            group: None,
            blend: Blend::Normal,
        }
    }
}

impl Shape {
    /// A shape with no fill and no stroke.
    pub fn new(id: u32, rect: Rect, shape: ShapeKind) -> Self {
        Self {
            id,
            rect,
            rotation: 0.0,
            shape,
            fill: None,
            stroke: None,
            radius_mm: 0.0,
            opacity: 1.0,
            shadow: None,
            locked: false,
            hidden: false,
            group: None,
            blend: Blend::Normal,
        }
    }
}

impl Element {
    pub fn id(&self) -> u32 {
        match self {
            Self::Photo(e) => e.id,
            Self::Text(e) => e.id,
            Self::Shape(e) => e.id,
        }
    }

    /// How it mixes with what is under it.
    pub fn blend(&self) -> Blend {
        match self {
            Self::Photo(e) => e.blend,
            Self::Text(e) => e.blend,
            Self::Shape(e) => e.blend,
        }
    }

    pub(crate) fn set_id(&mut self, id: u32) {
        match self {
            Self::Photo(e) => e.id = id,
            Self::Text(e) => e.id = id,
            Self::Shape(e) => e.id = id,
        }
    }

    /// What it is, for labels: "photo frame", "text box", "shape".
    pub fn noun(&self) -> &'static str {
        match self {
            Self::Photo(_) => "photo frame",
            Self::Text(_) => "text box",
            Self::Shape(_) => "shape",
        }
    }

    /// Rejects values no renderer could draw: non-finite numbers, sizes out of range, colours
    /// that are not `#RRGGBB`.
    pub fn check(&self) -> Result<()> {
        let (rect, rotation, opacity, shadow) = match self {
            Self::Photo(e) => (e.rect, e.rotation, e.opacity, &e.shadow),
            Self::Text(e) => (e.rect, e.rotation, e.opacity, &e.shadow),
            Self::Shape(e) => (e.rect, e.rotation, e.opacity, &e.shadow),
        };
        check_rect(rect)?;
        within("Rotation", rotation, -3600.0, 3600.0)?;
        within("Opacity", opacity, 0.0, 1.0)?;
        if let Some(s) = shadow {
            within("Shadow offset", s.dx_mm, -50.0, 50.0)?;
            within("Shadow offset", s.dy_mm, -50.0, 50.0)?;
            within("Shadow blur", s.blur_mm, 0.0, 50.0)?;
            within("Shadow opacity", s.opacity, 0.0, 1.0)?;
            check_color(&s.color)?;
        }
        match self {
            Self::Photo(e) => {
                within("Corner radius", e.radius_mm, 0.0, MAX_MM)?;
                within("Crop centre", e.crop.cx, 0.0, 1.0)?;
                within("Crop centre", e.crop.cy, 0.0, 1.0)?;
                within("Zoom", e.crop.zoom, 0.1, 20.0)?;
                check_stroke(e.border.as_ref())?;
                if let Some(a) = &e.adjust {
                    a.check()?;
                }
                if let Some(m) = &e.mask {
                    m.check()?;
                }
                if let Some(p) = &e.photo
                    && p.fp.len() > 128
                {
                    return invalid("A photo fingerprint is at most 128 characters.");
                }
            }
            Self::Text(e) => {
                if e.text.chars().count() > MAX_TEXT {
                    return invalid(format!("A text box holds at most {MAX_TEXT} characters."));
                }
                if crate::fonts().family(&e.font).is_none() {
                    return invalid("Choose one of the bundled fonts.");
                }
                within("Text size", e.size_pt, 1.0, 500.0)?;
                within("Line spacing", e.line_height, 0.5, 4.0)?;
                within("Letter spacing", e.letter_spacing, -20.0, 100.0)?;
                if !(100..=900).contains(&e.weight) {
                    return invalid("Font weight is 100 to 900.");
                }
                check_color(&e.color)?;
            }
            Self::Shape(e) => {
                within("Corner radius", e.radius_mm, 0.0, MAX_MM)?;
                if let Some(fill) = &e.fill {
                    check_color(fill)?;
                }
                check_stroke(e.stroke.as_ref())?;
            }
        }
        Ok(())
    }
}

fn check_rect(r: Rect) -> Result<()> {
    within("Position", r.x, -MAX_MM, MAX_MM)?;
    within("Position", r.y, -MAX_MM, MAX_MM)?;
    within("Width", r.w, 0.0, MAX_MM)?;
    within("Height", r.h, 0.0, MAX_MM)
}

fn check_stroke(stroke: Option<&Stroke>) -> Result<()> {
    if let Some(s) = stroke {
        within("Line width", s.width_mm, 0.0, 50.0)?;
        check_color(&s.color)?;
    }
    Ok(())
}

/// `value` must be a finite number from `lo` to `hi`.
pub(crate) fn within(what: &str, value: f64, lo: f64, hi: f64) -> Result<()> {
    if value.is_finite() && (lo..=hi).contains(&value) {
        Ok(())
    } else {
        invalid(format!("{what} must be from {lo} to {hi}."))
    }
}

/// Colours are `#RRGGBB`.
pub(crate) fn check_color(color: &str) -> Result<()> {
    let hex = color.strip_prefix('#').unwrap_or("");
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return invalid(format!("{color:?} is not a colour like #F7F1EB."));
    }
    Ok(())
}

fn invalid<T>(message: impl Into<String>) -> Result<T> {
    Err(DocError::Invalid(message.into()))
}
