//! The `adjust` op: exposure, contrast, warmth, saturation, black and white and looks on photos.
//! "adjust p12 exposure=0.5 warmth=20", "adjust s3 bw look=warm-film amount=60", "adjust s* none".

use album_doc::{Adjust, MAX_AMOUNT, MAX_EXPOSURE, builtin_looks};

use super::look::Spreads;
use super::{DesignOp, bad, photo, spread};
use crate::error::Result;

/// The photos an `adjust` op changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdjustTarget {
    Photo(u32),
    Spreads(Spreads),
}

/// What an `adjust` op sets; `None` leaves a value as it is. `reset` clears all first.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AdjustSet {
    pub reset: bool,
    pub exposure: Option<f64>,
    pub contrast: Option<f64>,
    pub warmth: Option<f64>,
    pub saturation: Option<f64>,
    pub mono: Option<bool>,
    /// `Some(None)` takes the look off.
    pub look: Option<Option<String>>,
    /// The look's amount, 0 to 100.
    pub amount: Option<f64>,
}

impl AdjustSet {
    /// The frame's adjustments after this op; `None` when they come back to neutral.
    pub fn apply(&self, old: Option<Adjust>) -> Option<Adjust> {
        let mut a = if self.reset {
            Adjust::default()
        } else {
            old.unwrap_or_default()
        };
        let set = |v: &mut f64, new: Option<f64>| {
            if let Some(n) = new {
                *v = n;
            }
        };
        set(&mut a.exposure, self.exposure);
        set(&mut a.contrast, self.contrast);
        set(&mut a.warmth, self.warmth);
        set(&mut a.saturation, self.saturation);
        if let Some(m) = self.mono {
            a.mono = m;
        }
        if let Some(look) = &self.look {
            a.look.clone_from(look);
        }
        set(&mut a.look_amount, self.amount);
        (!a.is_neutral()).then_some(a)
    }
}

const SYNTAX: &str = "adjust p12 exposure=0.5 contrast=10 warmth=20 saturation=-10 bw (or color, \
     none) look=warm-film (or none) amount=60";

/// A built-in look's id, or none to take the look off.
fn look(value: &str) -> Result<Option<String>> {
    if value == "none" {
        return Ok(None);
    }
    let looks = builtin_looks();
    if looks.iter().any(|l| l.id == value) {
        return Ok(Some(value.to_owned()));
    }
    let ids: Vec<&str> = looks.iter().map(|l| l.id.as_str()).collect();
    Err(bad(format!(
        "No look {value:?}. The looks: {}, or none.",
        ids.join(", ")
    )))
}

pub(super) fn adjust_op(words: &[&str]) -> Result<DesignOp> {
    let (first, rest) = words
        .split_first()
        .ok_or_else(|| bad(format!("Say which photos: {SYNTAX}.")))?;
    let target = if *first == "s*" || first.eq_ignore_ascii_case("all") {
        AdjustTarget::Spreads(Spreads::All)
    } else if first.starts_with(['s', 'S']) {
        AdjustTarget::Spreads(Spreads::One(spread(first)?))
    } else {
        AdjustTarget::Photo(photo(first)?)
    };
    if rest.is_empty() {
        return Err(bad(format!("Say what to change: {SYNTAX}.")));
    }
    let mut set = AdjustSet::default();
    for word in rest {
        let lower = word.to_ascii_lowercase();
        match lower.split_once('=') {
            None => match lower.as_str() {
                "bw" | "mono" => set.mono = Some(true),
                "color" | "colour" => set.mono = Some(false),
                "none" | "reset" => set.reset = true,
                _ => return Err(bad(format!("Cannot read {word:?}: {SYNTAX}."))),
            },
            Some(("look", value)) => set.look = Some(look(value)?),
            Some(("amount", value)) => {
                let v = value
                    .parse::<f64>()
                    .ok()
                    .filter(|v| (0.0..=MAX_AMOUNT).contains(v))
                    .ok_or_else(|| bad(format!("amount is a number from 0 to {MAX_AMOUNT}.")))?;
                set.amount = Some(v);
            }
            Some((key, value)) => {
                let (slot, most) = match key {
                    "exposure" => (&mut set.exposure, MAX_EXPOSURE),
                    "contrast" => (&mut set.contrast, MAX_AMOUNT),
                    "warmth" => (&mut set.warmth, MAX_AMOUNT),
                    "saturation" => (&mut set.saturation, MAX_AMOUNT),
                    _ => return Err(bad(format!("No adjustment {key}: {SYNTAX}."))),
                };
                let v = value
                    .parse::<f64>()
                    .ok()
                    .filter(|v| v.is_finite() && v.abs() <= most)
                    .ok_or_else(|| bad(format!("{key} is a number from -{most} to {most}.")))?;
                *slot = Some(v);
            }
        }
    }
    Ok(DesignOp::Adjust { target, set })
}
