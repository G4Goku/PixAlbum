//! The ornament op: `ornament s3 lotus-mandala at=top size=40 foil=gold color=#C9A24A`, or
//! `ornament s3 clear`.

use album_doc::{Foil, ornaments};
use album_layout::Side;

use super::look::{in_range, side};
use super::{DesignOp, bad, hex, spread};
use crate::error::Result;

/// A new ornament: which, where, how big, and its finish.
#[derive(Debug, Clone, PartialEq)]
pub struct OrnamentAdd {
    pub id: String,
    pub at: Side,
    /// The longest side in mm (a strip's height); None for the default.
    pub size_mm: Option<f64>,
    /// None for the default (gold, flat for film); Some(None) for flat colour.
    pub foil: Option<Option<Foil>>,
    pub color: Option<String>,
}

pub(super) fn ornament_op(words: &[&str]) -> Result<DesignOp> {
    let usage = || bad("Write ornament s3 lotus-mandala at=top, or ornament s3 clear.");
    let (s, what, options) = match words {
        [s, what, options @ ..] => (spread(s)?, *what, options),
        _ => return Err(usage()),
    };
    if what.eq_ignore_ascii_case("clear") {
        if !options.is_empty() {
            return Err(usage());
        }
        return Ok(DesignOp::Ornament {
            spread: s,
            add: None,
        });
    }
    let id = what.to_ascii_lowercase();
    if ornaments().get(&id).is_none() {
        return Err(bad(format!(
            "No ornament {what}. Ornaments: {}.",
            ornaments().ids()
        )));
    }
    let mut add = OrnamentAdd {
        id,
        at: Side::Middle,
        size_mm: None,
        foil: None,
        color: None,
    };
    for option in options {
        let (key, value) = option.split_once('=').ok_or_else(usage)?;
        match key.to_ascii_lowercase().as_str() {
            "at" => add.at = side(value)?,
            "size" => add.size_mm = Some(in_range(value, "size", 5.0, 400.0)?),
            "foil" => add.foil = Some(foil(value)?),
            "color" | "colour" => add.color = Some(hex(value)?),
            _ => {
                return Err(bad(format!(
                    "An ornament takes at=, size=, foil= and color=, not {key}=."
                )));
            }
        }
    }
    Ok(DesignOp::Ornament {
        spread: s,
        add: Some(add),
    })
}

fn foil(word: &str) -> Result<Option<Foil>> {
    let word = word.to_ascii_lowercase();
    if word == "none" {
        return Ok(None);
    }
    Foil::ALL
        .into_iter()
        .find(|f| f.word() == word)
        .map(Some)
        .ok_or_else(|| {
            bad(format!(
                "foil is gold, rose-gold, silver or none, not {word}."
            ))
        })
}
