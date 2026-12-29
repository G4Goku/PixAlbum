//! What sits on a spread: photo frames, text boxes and shapes, plus the checks every edit runs
//! on them. Geometry is in millimetres from the top-left of the spread's trim box.
//!
//! Every element has the same "look" fields (opacity, shadow) and layer state (locked, hidden,
//! group). They are repeated per kind rather than flattened, so the JSON stays flat and the
//! generated TypeScript types stay simple.

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::adjust::Adjust;
use crate::mask::{Blend, Fade, FrameMask};
use crate::ornament::Foil;

pub(crate) use crate::check::{check_color, within};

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
    /// A radius for each corner (top left, top right, bottom right, bottom left) in place of
    /// `radius_mm`: left out of the file when they are all the same.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corners_mm: Option<[f64; 4]>,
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
    /// A bundled family (`assets/fonts/fonts.json`) or one of the user's own (`CustomFonts`).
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
    /// Sample words an album design placed: the editor shows them to type over, nothing prints
    /// them. Left out of the file when they are the user's own words.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sample: bool,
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
    /// A radius for each corner of a rectangle, as a photo frame's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corners_mm: Option<[f64; 4]>,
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
    /// The art an `Ornament` draws: an id from `assets/ornaments/`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ornament: Option<String>,
    /// A metal foil in place of the fill colour (a line's stroke colour).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub foil: Option<Foil>,
    /// Fades out toward an edge, and then casts no shadow; lines do not fade. Left out of the
    /// file when unset.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fade: Option<Fade>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ShapeKind {
    Rectangle,
    Ellipse,
    /// From the rect's left-middle to its right-middle; rotate it for other angles.
    Line,
    /// Vector art from the ornament catalogue, filled and stroked like the other shapes.
    Ornament,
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
            corners_mm: None,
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
            sample: false,
        }
    }

    /// Whether it leaves ink: shown, with words of the user's own.
    pub fn prints(&self) -> bool {
        !self.hidden && !self.sample && !self.text.trim().is_empty()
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
            corners_mm: None,
            opacity: 1.0,
            shadow: None,
            locked: false,
            hidden: false,
            group: None,
            blend: Blend::Normal,
            ornament: None,
            foil: None,
            fade: None,
        }
    }

    /// An ornament from the catalogue, filled with `fill` (`#RRGGBB`).
    pub fn ornament(id: u32, rect: Rect, ornament: &str, fill: &str) -> Self {
        Self {
            ornament: Some(ornament.into()),
            fill: Some(fill.into()),
            ..Self::new(id, rect, ShapeKind::Ornament)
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
}
