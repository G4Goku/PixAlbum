//! Claude Code's edit ops: one short line each ("swap p12 p40", "layout s3 next"), read into
//! [`DesignOp`]. `design.rs` turns them into album edits. [`OPS_HELP`] is the syntax, served to
//! Claude as `pixalbum://help/ops` and with every op it cannot read.

use album_doc::Texture;

use crate::error::{LibraryError, Result};

/// The op syntax, as Claude reads it.
pub const OPS_HELP: &str = "\
Edit ops, one a string, run in order; all or nothing, one undo step.
sN = spread at position N when the op runs; pN = photo id.
swap p12 p40 - two photos change places
replace p12 p55 - p55 takes p12's frame
add s3 p55 p56 - photos join spread 3, laid out again
remove p12 - p12 leaves its spread, laid out again
layout s3 next|prev|best|<layout id>
text s3 \"Our day\" - its first text box (a title on a spread without photos); \"\" removes text
background s3 #1E1E1E (or: background s3 linen|paper|canvas|speckle #3B0F1A)
move s3 5 - spread 3 becomes spread 5
insert 4 - a blank spread at 4
delete s3 s5 - needs confirm=true
style royal-heritage - the album's style
undo, redo - alone in a call";

/// One change Claude asks for. Spreads are numbers from 1, as in the outline.
#[derive(Debug, Clone, PartialEq)]
pub enum DesignOp {
    Swap(u32, u32),
    Replace {
        old: u32,
        new: u32,
    },
    Add {
        spread: u32,
        photos: Vec<u32>,
    },
    Remove(u32),
    Layout {
        spread: u32,
        pick: LayoutPick,
    },
    Text {
        spread: u32,
        text: String,
    },
    Background {
        spread: u32,
        texture: Option<Texture>,
        color: String,
    },
    Move {
        spread: u32,
        to: u32,
    },
    Insert {
        at: u32,
    },
    Delete {
        spreads: Vec<u32>,
    },
    Style(String),
    Undo,
    Redo,
    Help,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutPick {
    Next,
    Prev,
    Best,
    Id(String),
}

impl DesignOp {
    /// Undo, redo and help stand alone: they are not changes to batch.
    pub fn alone(&self) -> bool {
        matches!(self, DesignOp::Undo | DesignOp::Redo | DesignOp::Help)
    }
}

/// Reads one op.
pub fn parse_op(text: &str) -> Result<DesignOp> {
    let text = text.trim();
    let (verb, rest) = text
        .split_once(char::is_whitespace)
        .map_or((text, ""), |(v, r)| (v, r.trim()));
    let verb = verb.to_ascii_lowercase();
    if verb == "text" {
        return text_op(rest);
    }
    let words: Vec<&str> = rest.split_whitespace().collect();
    let op = match (verb.as_str(), words.as_slice()) {
        ("swap", [a, b]) => DesignOp::Swap(photo(a)?, photo(b)?),
        ("replace", [old, new]) => DesignOp::Replace {
            old: photo(old)?,
            new: photo(new)?,
        },
        ("add", [s, photos @ ..]) if !photos.is_empty() => DesignOp::Add {
            spread: spread(s)?,
            photos: photos.iter().map(|p| photo(p)).collect::<Result<_>>()?,
        },
        ("remove", [p]) => DesignOp::Remove(photo(p)?),
        ("layout", [s, pick]) => DesignOp::Layout {
            spread: spread(s)?,
            pick: match pick.to_ascii_lowercase().as_str() {
                "next" => LayoutPick::Next,
                "prev" | "previous" => LayoutPick::Prev,
                "best" => LayoutPick::Best,
                _ => LayoutPick::Id((*pick).to_owned()),
            },
        },
        ("background", [s, color]) => DesignOp::Background {
            spread: spread(s)?,
            texture: None,
            color: hex(color)?,
        },
        ("background", [s, texture, color]) => DesignOp::Background {
            spread: spread(s)?,
            texture: Some(texture_named(texture)?),
            color: hex(color)?,
        },
        ("move", [s, to]) => DesignOp::Move {
            spread: spread(s)?,
            to: number(to)?,
        },
        ("insert", [at]) => DesignOp::Insert { at: number(at)? },
        ("delete", spreads) if !spreads.is_empty() => DesignOp::Delete {
            spreads: spreads.iter().map(|s| spread(s)).collect::<Result<_>>()?,
        },
        ("style", [id]) => DesignOp::Style((*id).to_owned()),
        ("undo", []) => DesignOp::Undo,
        ("redo", []) => DesignOp::Redo,
        ("help", []) => DesignOp::Help,
        _ => return Err(bad(format!("Cannot read the op {text:?}."))),
    };
    Ok(op)
}

/// `text s3 "Our day"`; the quotes may be left out, and `""` removes the text.
fn text_op(rest: &str) -> Result<DesignOp> {
    let (s, words) = rest
        .split_once(char::is_whitespace)
        .map_or((rest, ""), |(s, w)| (s, w.trim()));
    if s.is_empty() {
        return Err(bad("Say which spread: text s3 \"Our day\"."));
    }
    let quoted = ['"', '\u{201C}', '\u{201D}'];
    let text = match words.strip_prefix(quoted) {
        Some(inner) => inner.strip_suffix(quoted).ok_or_else(|| {
            bad(format!(
                "The text {words} has no closing quote: text s3 \"Our day\"."
            ))
        })?,
        None => words,
    };
    Ok(DesignOp::Text {
        spread: spread(s)?,
        text: text.replace("\\n", "\n"),
    })
}

fn photo(word: &str) -> Result<u32> {
    word.strip_prefix(['p', 'P'])
        .and_then(|d| d.parse::<u32>().ok())
        .filter(|&id| id > 0)
        .ok_or_else(|| bad(format!("{word} is not a photo id: they look like p0412.")))
}

fn spread(word: &str) -> Result<u32> {
    word.strip_prefix(['s', 'S'])
        .and_then(|d| d.parse::<u32>().ok())
        .filter(|&n| n > 0)
        .ok_or_else(|| bad(format!("{word} is not a spread: they look like s3.")))
}

/// A position, with or without the `s`.
fn number(word: &str) -> Result<u32> {
    word.strip_prefix(['s', 'S'])
        .unwrap_or(word)
        .parse::<u32>()
        .ok()
        .filter(|&n| n > 0)
        .ok_or_else(|| bad(format!("{word} is not a spread position: 1 or more.")))
}

fn hex(word: &str) -> Result<String> {
    let digits = word.strip_prefix('#').unwrap_or(word);
    if digits.len() == 6 && digits.chars().all(|c| c.is_ascii_hexdigit()) {
        Ok(format!("#{}", digits.to_ascii_uppercase()))
    } else {
        Err(bad(format!(
            "{word} is not a colour: they look like #1E1E1E."
        )))
    }
}

fn texture_named(word: &str) -> Result<Texture> {
    match word.to_ascii_lowercase().as_str() {
        "paper" => Ok(Texture::Paper),
        "linen" => Ok(Texture::Linen),
        "canvas" => Ok(Texture::Canvas),
        "speckle" => Ok(Texture::Speckle),
        _ => Err(bad(format!(
            "No texture {word}: paper, linen, canvas or speckle."
        ))),
    }
}

fn bad(message: impl Into<String>) -> LibraryError {
    LibraryError::Invalid(message.into())
}

#[cfg(test)]
#[path = "design_ops_tests.rs"]
mod tests;
