//! Reading the ops that change how things look: `crop`, `frames` and `text` with its options.
//! The values are checked here (ranges, colours); fonts are checked when the op runs, so a
//! wrong one gets the list of fonts instead of the whole syntax.

use album_doc::{Blend, Brush, Fade, FadeEdge, MaskShape, PhotoFrame, Shadow, Stroke, TextAlign};
use album_layout::Side;

use crate::design_words::{Word, words};
use crate::error::{LibraryError, Result};

use super::{AdjustTarget, DesignOp, hex, photo, spread};

/// What a crop op sets.
#[derive(Debug, Clone, PartialEq)]
pub enum CropSet {
    /// The smart crop that fills the frame.
    Auto,
    /// A zoom (1–4) and, if given, the centre (0–1 across and down the photo).
    Set {
        zoom: f64,
        centre: Option<(f64, f64)>,
    },
}

/// One spread or all of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spreads {
    One(u32),
    All,
}

/// What a frames op changes; `None` keeps what the frame has.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FrameLook {
    pub border: Option<Option<Stroke>>,
    /// Top left, top right, bottom right, bottom left.
    pub corners_mm: Option<[f64; 4]>,
    pub shadow: Option<Option<Shadow>>,
    pub shape: Option<MaskShape>,
    pub fade: Option<Option<Fade>>,
    pub brush: Option<Option<Brush>>,
    pub blend: Option<Blend>,
}

impl FrameLook {
    /// Gives frame `f` what this look sets; a mask that cuts nothing is dropped.
    pub fn apply(&self, f: &mut PhotoFrame) {
        if let Some(border) = &self.border {
            f.border.clone_from(border);
        }
        if let Some(c) = self.corners_mm {
            f.radius_mm = c[0];
            f.corners_mm = c.iter().any(|r| *r != c[0]).then_some(c);
        }
        if let Some(shadow) = &self.shadow {
            f.shadow.clone_from(shadow);
        }
        let mut mask = f.mask.unwrap_or_default();
        if let Some(shape) = self.shape {
            mask.shape = shape;
        }
        if let Some(fade) = self.fade {
            mask.fade = fade;
        }
        if let Some(brush) = self.brush {
            mask.brush = brush;
        }
        f.mask = (!mask.is_plain()).then_some(mask);
        if let Some(blend) = self.blend {
            f.blend = blend;
        }
    }
}

const FRAMES: &str = "frames s3 border 0.5 #C9A227 radius 2 shadow soft shape oval fade left 40 \
     brush 30 blend multiply";

/// The value after `what` that matches one of `all` by its word.
fn named<T: Copy>(
    value: Option<&&str>,
    what: &str,
    all: &[T],
    word: fn(T) -> &'static str,
) -> Result<T> {
    let words = || all.iter().map(|&v| word(v)).collect::<Vec<_>>().join("|");
    let value = value.ok_or_else(|| bad(format!("Name the {what}: {}.", words())))?;
    let v = value.to_ascii_lowercase();
    all.iter()
        .copied()
        .find(|&t| word(t) == v || (v == "rectangle" && word(t) == "rect"))
        .ok_or_else(|| bad(format!("No {what} {value:?}: {}.", words())))
}

/// Which text box a text op means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextTarget {
    /// The first (on a spread without photos and without text: a new title).
    First,
    /// The nth, counting from 1 in stacking order.
    Nth(u32),
    /// A new box on that side: in the free space, or `over` the largest photo there.
    Add { at: Side, over: bool },
}

/// What a text op changes; `None` keeps (or, for a new box, takes the style's).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TextLook {
    pub font: Option<String>,
    pub size_pt: Option<f64>,
    pub color: Option<String>,
    pub align: Option<TextAlign>,
}

impl TextLook {
    pub fn is_empty(&self) -> bool {
        *self == TextLook::default()
    }
}

/// The soft shadow of the Royal Heritage style, and a stronger one.
fn shadow_named(name: &str) -> Result<Option<Shadow>> {
    let shadow = |dy_mm: f64, blur_mm: f64, opacity: f64| Shadow {
        dx_mm: 0.0,
        dy_mm,
        blur_mm,
        color: "#000000".into(),
        opacity,
    };
    match name.to_ascii_lowercase().as_str() {
        "soft" => Ok(Some(shadow(1.5, 4.0, 0.35))),
        "strong" => Ok(Some(shadow(3.0, 8.0, 0.5))),
        "none" => Ok(None),
        _ => Err(bad(format!("No shadow {name}: soft, strong or none."))),
    }
}

/// `crop p12 1.6 0.4 0.3`, `crop p12 1.6` or `crop p12 auto`.
pub(super) fn crop_op(words: &[&str]) -> Result<DesignOp> {
    let (p, rest) = words
        .split_first()
        .ok_or_else(|| bad("Say which photo: crop p12 1.6 0.4 0.3."))?;
    let crop = match rest {
        [auto] if auto.eq_ignore_ascii_case("auto") => CropSet::Auto,
        [zoom] => CropSet::Set {
            zoom: in_range(zoom, "The zoom", 1.0, 4.0)?,
            centre: None,
        },
        [zoom, x, y] => CropSet::Set {
            zoom: in_range(zoom, "The zoom", 1.0, 4.0)?,
            centre: Some((
                in_range(x, "The centre", 0.0, 1.0)?,
                in_range(y, "The centre", 0.0, 1.0)?,
            )),
        },
        _ => {
            return Err(bad(
                "A crop is crop p12 1.6 0.4 0.3 (zoom, centre) or crop p12 auto.",
            ));
        }
    };
    Ok(DesignOp::Crop {
        photo: photo(p)?,
        crop,
    })
}

/// `frames s3 border 0.5 #C9A227 radius 2 shadow soft`, `frames p12 shape oval fade edges 30
/// blend multiply`, `frames s* plain`.
pub(super) fn frames_op(words: &[&str]) -> Result<DesignOp> {
    let (s, mut rest) = words
        .split_first()
        .ok_or_else(|| bad(format!("Say which frames: {FRAMES} (or p12, s*).")))?;
    let target = if *s == "s*" || s.eq_ignore_ascii_case("all") {
        AdjustTarget::Spreads(Spreads::All)
    } else if s.starts_with(['s', 'S']) {
        AdjustTarget::Spreads(Spreads::One(spread(s)?))
    } else {
        AdjustTarget::Photo(photo(s)?)
    };
    let mut look = FrameLook::default();
    while let Some((word, after)) = rest.split_first() {
        rest = after;
        match word.to_ascii_lowercase().as_str() {
            "plain" => {
                look.border = Some(None);
                look.corners_mm = Some([0.0; 4]);
                look.shadow = Some(None);
                look.shape = Some(MaskShape::Rect);
                look.fade = Some(None);
                look.brush = Some(None);
                look.blend = Some(Blend::Normal);
            }
            "brush" => match rest {
                [none, after @ ..] if none.eq_ignore_ascii_case("none") => {
                    look.brush = Some(None);
                    rest = after;
                }
                [size, after @ ..] if size.parse::<f64>().is_ok() => {
                    let size = in_range(size, "A brush edge", 5.0, 100.0)? / 100.0;
                    look.brush = Some(Some(Brush { size }));
                    rest = after;
                }
                _ => {
                    return Err(bad(
                        "A brush edge is brush 40 (% of half the frame's shorter side) or brush none.",
                    ));
                }
            },
            "shape" => {
                look.shape = Some(named(
                    rest.first(),
                    "shape",
                    &MaskShape::ALL,
                    MaskShape::word,
                )?);
                rest = &rest[1..];
            }
            "blend" => {
                look.blend = Some(named(rest.first(), "blend", &Blend::ALL, Blend::word)?);
                rest = &rest[1..];
            }
            "fade" => match rest {
                [none, after @ ..] if none.eq_ignore_ascii_case("none") => {
                    look.fade = Some(None);
                    rest = after;
                }
                [edge, size, after @ ..] if size.parse::<f64>().is_ok() => {
                    let edge = named(Some(edge), "fade edge", &FadeEdge::ALL, FadeEdge::word)?;
                    let size = in_range(size, "A fade", 5.0, 100.0)? / 100.0;
                    look.fade = Some(Some(Fade { edge, size }));
                    rest = after;
                }
                _ => {
                    return Err(bad(
                        "A fade is fade left 40 (left, right, top, bottom, edges, sides or ends, then % of the frame) or fade none.",
                    ));
                }
            },
            "border" => match rest {
                [none, after @ ..] if none.eq_ignore_ascii_case("none") => {
                    look.border = Some(None);
                    rest = after;
                }
                [width, color, after @ ..] => {
                    look.border = Some(Some(Stroke {
                        width_mm: in_range(width, "A border", 0.1, 10.0)?,
                        color: hex(color)?,
                    }));
                    rest = after;
                }
                _ => {
                    return Err(bad(
                        "A border is border 0.5 #C9A227 (mm, colour) or border none.",
                    ));
                }
            },
            "radius" => {
                let n = rest
                    .iter()
                    .take(4)
                    .take_while(|w| w.parse::<f64>().is_ok())
                    .count();
                let (given, after) = rest.split_at(n);
                let mm = |w: &&str| in_range(w, "The radius", 0.0, 50.0);
                look.corners_mm = Some(match given {
                    [r] => [mm(r)?; 4],
                    [tl, tr, br, bl] => [mm(tl)?, mm(tr)?, mm(br)?, mm(bl)?],
                    _ => {
                        return Err(bad(
                            "Give the corner radius in mm: radius 2, or radius 8 0 8 0 for each corner from the top left, clockwise.",
                        ));
                    }
                });
                rest = after;
            }
            "shadow" => {
                let (name, after) = rest
                    .split_first()
                    .ok_or_else(|| bad("Name the shadow: shadow soft, strong or none."))?;
                look.shadow = Some(shadow_named(name)?);
                rest = after;
            }
            other => {
                return Err(bad(format!(
                    "frames takes border, radius, shadow, shape, fade, brush, blend or plain, not {other:?}."
                )));
            }
        }
    }
    if look == FrameLook::default() {
        return Err(bad(format!("Say what to change: {FRAMES}.")));
    }
    Ok(DesignOp::Frames { target, look })
}

/// `text s3 [2|add] ["Our day"] [font=… size=… color=… align=… at=…]`. Unquoted words join
/// into the text; `""` removes it.
pub(super) fn text_op(rest: &str) -> Result<DesignOp> {
    let all = words(rest)?;
    let Some((Word::Plain(s), mut rest)) = all.split_first() else {
        return Err(bad("Say which spread: text s3 \"Our day\"."));
    };
    let spread = spread(s)?;
    let mut target = TextTarget::First;
    if let Some((Word::Plain(w), after)) = rest.split_first() {
        if w.eq_ignore_ascii_case("add") {
            target = TextTarget::Add {
                at: Side::Bottom,
                over: false,
            };
            rest = after;
        } else if let Ok(n) = w.parse::<u32>() {
            if n == 0 {
                return Err(bad("Text boxes count from 1: text s3 2 \"…\"."));
            }
            target = TextTarget::Nth(n);
            rest = after;
        }
    }
    let mut text: Option<String> = None;
    let mut plain: Vec<&str> = Vec::new();
    let mut look = TextLook::default();
    for word in rest {
        match word {
            Word::Quoted(q) => text = Some(q.clone()),
            Word::Plain(p) => plain.push(p),
            Word::Pair(key, value) => match key.as_str() {
                "font" => look.font = Some(value.clone()),
                "size" => look.size_pt = Some(in_range(value, "The size", 4.0, 200.0)?),
                "color" | "colour" => look.color = Some(hex(value)?),
                "align" => look.align = Some(align(value)?),
                "at" => match &mut target {
                    TextTarget::Add { at, .. } => *at = side(value)?,
                    _ => return Err(bad("at= goes with add: text s3 add \"…\" at=bottom.")),
                },
                "on" => match &mut target {
                    TextTarget::Add { over, .. } if value.eq_ignore_ascii_case("photos") => {
                        *over = true;
                    }
                    TextTarget::Add { .. } => {
                        return Err(bad(format!("on= is on=photos, not on={value}.")));
                    }
                    _ => return Err(bad("on=photos goes with add: text s3 add \"…\" on=photos.")),
                },
                other => {
                    return Err(bad(format!(
                        "text takes font, size, color, align, at and on, not {other}=."
                    )));
                }
            },
        }
    }
    if !plain.is_empty() {
        if text.is_some() {
            return Err(bad(format!(
                "Only one text, in quotes: text s3 \"Our day\" size=30 (also found {:?}).",
                plain.join(" ")
            )));
        }
        text = Some(plain.join(" "));
    }
    if text.is_none() && look.is_empty() {
        return Err(bad(
            "Give the text, a look, or both: text s3 \"Our day\" size=30.",
        ));
    }
    if matches!(target, TextTarget::Add { .. })
        && text.as_deref().is_none_or(|t| t.trim().is_empty())
    {
        return Err(bad("Say what to add: text s3 add \"Est. 2026\" at=bottom."));
    }
    Ok(DesignOp::Text {
        spread,
        target,
        text,
        look,
    })
}

fn align(word: &str) -> Result<TextAlign> {
    match word.to_ascii_lowercase().as_str() {
        "left" => Ok(TextAlign::Left),
        "center" | "centre" => Ok(TextAlign::Center),
        "right" => Ok(TextAlign::Right),
        _ => Err(bad(format!("align is left, center or right, not {word}."))),
    }
}

pub(super) fn side(word: &str) -> Result<Side> {
    match word.to_ascii_lowercase().as_str() {
        "top" => Ok(Side::Top),
        "bottom" => Ok(Side::Bottom),
        "left" => Ok(Side::Left),
        "right" => Ok(Side::Right),
        "middle" | "center" | "centre" => Ok(Side::Middle),
        _ => Err(bad(format!(
            "at is top, bottom, left, right or middle, not {word}."
        ))),
    }
}

pub(super) fn in_range(word: &str, what: &str, lo: f64, hi: f64) -> Result<f64> {
    word.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && (lo..=hi).contains(v))
        .ok_or_else(|| bad(format!("{what} is a number from {lo} to {hi}, not {word}.")))
}

fn bad(message: impl Into<String>) -> LibraryError {
    LibraryError::Invalid(message.into())
}
