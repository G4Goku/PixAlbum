//! Claude Code's edit ops: one short line each ("swap p12 p40", "layout s3 next"), read into
//! [`DesignOp`]. `design.rs` turns them into album edits. [`OPS_HELP`] is the syntax, served to
//! Claude as `pixalbum://help/ops` and with every op it cannot read.

use album_doc::Texture;

use crate::error::{LibraryError, Result};
pub use adjust::{AdjustSet, AdjustTarget};
pub use look::{CropSet, FrameLook, Spreads, TextLook, TextTarget};
pub use ornament::OrnamentAdd;

/// The op syntax, as Claude reads it.
pub const OPS_HELP: &str = "\
Edit ops, one a string, run in order; all or nothing, one undo step.
sN = spread at position N when the op runs; pN = photo id.
swap p12 p40 - they change places
replace p12 p55 - p55 takes p12's frame
add s3 p55 p56 - join spread 3, laid out again, as are the next three
remove p12 - leaves its spread
photos s3 p12 p40 p41 - spread 3 holds just these (from any spread)
hero s3 p12 - p12 in the largest frame
layout s3 next|prev|best|<layout id> - ids: view spreads=3 mode=layouts; plain after a design: without its look
crop p12 1.6 0.4 0.3 - zoom 1-4, centre x y 0-1 (optional); crop p12 auto
frames s3 border 0.5 #C9A227 radius 2 shadow soft|strong shape oval|circle|arch|round-left|round-right|lens|wave fade left|right|top|bottom|edges|sides|ends 40 brush 30 blend multiply|screen|overlay|soft-light|darken|lighten - or p12, s*; border/shadow/fade/brush none; plain
adjust p12 exposure=0.5 contrast=10 warmth=20 saturation=-10 bw look=golden-hour amount=70 - or s3, s*; color undoes bw; look=none; adjust p12 none. Looks: warm-film soft-matte golden-hour cool-fade rich-contrast sepia, or the project's (status)
text s3 \"Our day\" - its first text box (a title if no photos); \"\" removes text
text s3 2 \"With love\" font=\"Great Vibes\" size=36 color=#C9A227 align=center - 2nd box, with a look
text s3 add \"Est. 2026\" at=top|bottom|left|right|middle - a new box in the free space there; on=photos: over the photo there
ornament s3 lotus-mandala at=top size=40 foil=gold|rose-gold|silver|none color=#C9A227 - art in the free space there; a wrong id lists them; ornament s3 clear
background s3 #1E1E1E or linen|paper|canvas|speckle #3B0F1A
move s3 5 - spread 3 becomes 5
insert 4 - a blank spread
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
    /// The spread holds exactly these photos.
    Photos {
        spread: u32,
        photos: Vec<u32>,
    },
    Hero {
        spread: u32,
        photo: u32,
    },
    Crop {
        photo: u32,
        crop: CropSet,
    },
    /// Border, corners, shadow, mask and blend of one photo's frame or a spread's frames.
    Frames {
        target: AdjustTarget,
        look: FrameLook,
    },
    /// Exposure, contrast, colour on one photo or a spread's photos.
    Adjust {
        target: AdjustTarget,
        set: AdjustSet,
    },
    Layout {
        spread: u32,
        pick: LayoutPick,
        /// An album design's photo places without its look.
        plain: bool,
    },
    Text {
        spread: u32,
        target: TextTarget,
        /// None changes only the look; "" removes the text.
        text: Option<String>,
        look: TextLook,
    },
    Background {
        spread: u32,
        texture: Option<Texture>,
        color: String,
    },
    /// An ornament in a side's free space; None clears the spread's ornaments.
    Ornament {
        spread: u32,
        add: Option<OrnamentAdd>,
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
        return look::text_op(rest);
    }
    let words: Vec<&str> = rest.split_whitespace().collect();
    match verb.as_str() {
        "crop" => return look::crop_op(&words),
        "frames" => return look::frames_op(&words),
        "adjust" => return adjust::adjust_op(&words),
        "ornament" => return ornament::ornament_op(&words),
        _ => {}
    }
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
        ("photos", [s, photos @ ..]) if !photos.is_empty() => DesignOp::Photos {
            spread: spread(s)?,
            photos: photos.iter().map(|p| photo(p)).collect::<Result<_>>()?,
        },
        ("hero", [s, p]) => DesignOp::Hero {
            spread: spread(s)?,
            photo: photo(p)?,
        },
        ("layout", [s, pick, plain @ ..]) if matches!(plain, [] | ["plain"]) => DesignOp::Layout {
            spread: spread(s)?,
            pick: match pick.to_ascii_lowercase().as_str() {
                "next" => LayoutPick::Next,
                "prev" | "previous" => LayoutPick::Prev,
                "best" => LayoutPick::Best,
                _ => LayoutPick::Id((*pick).to_owned()),
            },
            plain: !plain.is_empty(),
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

#[path = "design_ops_look.rs"]
mod look;

#[path = "design_ops_adjust.rs"]
mod adjust;

#[path = "design_ops_ornament.rs"]
mod ornament;

#[cfg(test)]
#[path = "design_ops_tests.rs"]
mod tests;
