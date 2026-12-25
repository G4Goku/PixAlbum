//! The `adjust` op: exposure, contrast, warmth, saturation and black and white on photos.
//! "adjust p12 exposure=0.5 warmth=20", "adjust s3 bw", "adjust s* none".

use album_doc::{Adjust, MAX_AMOUNT, MAX_EXPOSURE};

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
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AdjustSet {
    pub reset: bool,
    pub exposure: Option<f64>,
    pub contrast: Option<f64>,
    pub warmth: Option<f64>,
    pub saturation: Option<f64>,
    pub mono: Option<bool>,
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
        (!a.is_neutral()).then_some(a)
    }
}

const SYNTAX: &str =
    "adjust p12 exposure=0.5 contrast=10 warmth=20 saturation=-10 bw (or color, none)";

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
