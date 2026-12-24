//! Reading the ops that change how things look: `crop`, `frames` and `text` with its options.
//! The values are checked here (ranges, colours); fonts are checked when the op runs, so a
//! wrong one gets the list of fonts instead of the whole syntax.

use album_doc::{Shadow, Stroke, TextAlign};
use album_layout::Side;

use crate::design_words::{Word, words};
use crate::error::{LibraryError, Result};

use super::{DesignOp, hex, photo, spread};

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
    pub radius_mm: Option<f64>,
    pub shadow: Option<Option<Shadow>>,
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

/// `frames s3 border 0.5 #C9A227 radius 2 shadow soft`, `frames s* plain`.
pub(super) fn frames_op(words: &[&str]) -> Result<DesignOp> {
    let (s, mut rest) = words
        .split_first()
        .ok_or_else(|| bad("Say which spread: frames s3 border 0.5 #C9A227."))?;
    let spreads = if *s == "s*" || s.eq_ignore_ascii_case("all") {
        Spreads::All
    } else {
        Spreads::One(spread(s)?)
    };
    let mut look = FrameLook::default();
    while let Some((word, after)) = rest.split_first() {
        rest = after;
        match word.to_ascii_lowercase().as_str() {
            "plain" => {
                look.border = Some(None);
                look.radius_mm = Some(0.0);
                look.shadow = Some(None);
            }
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
                let (r, after) = rest
                    .split_first()
                    .ok_or_else(|| bad("Give the corner radius in mm: radius 2."))?;
                look.radius_mm = Some(in_range(r, "The radius", 0.0, 50.0)?);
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
                    "frames takes border, radius, shadow or plain, not {other:?}."
                )));
            }
        }
    }
    if look == FrameLook::default() {
        return Err(bad(
            "Say what to change: frames s3 border 0.5 #C9A227 radius 2 shadow soft.",
        ));
    }
    Ok(DesignOp::Frames { spreads, look })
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

fn side(word: &str) -> Result<Side> {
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

fn in_range(word: &str, what: &str, lo: f64, hi: f64) -> Result<f64> {
    word.parse::<f64>()
        .ok()
        .filter(|v| v.is_finite() && (lo..=hi).contains(v))
        .ok_or_else(|| bad(format!("{what} is a number from {lo} to {hi}, not {word}.")))
}

fn bad(message: impl Into<String>) -> LibraryError {
    LibraryError::Invalid(message.into())
}
