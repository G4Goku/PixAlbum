//! Layout templates: a split tree of photo slots, read from a compact notation.
//!
//! Notation (one line per layout in `assets/templates/layouts.json`):
//! - `S` a photo slot, `H` a hero slot (the photo the layout is built around);
//! - after a slot, `!` bleeds on every edge it touches (to the fold on the fold side) and `^`
//!   bleeds on the outer edges only;
//! - `_` empty space;
//! - `row(a, b, …)` side by side, `col(a, b, …)` stacked;
//! - `:2` after any part gives it that weight along its split (default 1).
//!
//! For example `row(H!:2, col(S, S))`: a hero two-thirds wide that bleeds off the page, and two
//! photos stacked beside it.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::LayoutError;
use crate::look::{Decor, Item, SlotLook, Tone};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Scope {
    /// One page; spreads pair two page layouts.
    Page,
    /// A whole spread, as two pages or across the fold.
    Spread,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bleed {
    None,
    /// Outer (trim) edges only; the fold side keeps its margin.
    Outer,
    /// Every edge it touches: into the bleed on trim edges, to the fold on the fold side.
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Role {
    Normal,
    Hero,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Row(Vec<Part>),
    Col(Vec<Part>),
    Slot { role: Role, bleed: Bleed },
    Space,
}

/// A child of a split, with its weight along the split.
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    pub node: Node,
    pub weight: f64,
}

impl Node {
    /// Photo slots in the tree.
    pub fn slots(&self) -> usize {
        match self {
            Node::Row(parts) | Node::Col(parts) => parts.iter().map(|p| p.node.slots()).sum(),
            Node::Slot { .. } => 1,
            Node::Space => 0,
        }
    }

    /// Left and right swapped (rows reversed at every level), for the facing page.
    pub fn mirrored(&self) -> Node {
        let flip = |parts: &[Part]| -> Vec<Part> {
            parts
                .iter()
                .map(|p| Part {
                    node: p.node.mirrored(),
                    weight: p.weight,
                })
                .collect()
        };
        match self {
            Node::Row(parts) => Node::Row(flip(parts).into_iter().rev().collect()),
            Node::Col(parts) => Node::Col(flip(parts)),
            other => other.clone(),
        }
    }

    pub fn parse(text: &str) -> Result<Node, LayoutError> {
        let mut p = Parser {
            text: text.as_bytes(),
            at: 0,
        };
        let part = p.part()?;
        p.skip_space();
        if p.at != p.text.len() {
            return Err(p.error("unexpected text after the layout"));
        }
        if part.weight != 1.0 {
            return Err(p.error("a weight needs a row or column around it"));
        }
        Ok(part.node)
    }
}

impl fmt::Display for Node {
    /// The notation again (weights of 1 left out).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let list = |f: &mut fmt::Formatter<'_>, name: &str, parts: &[Part]| {
            write!(f, "{name}(")?;
            for (i, p) in parts.iter().enumerate() {
                if i > 0 {
                    write!(f, ", ")?;
                }
                write!(f, "{}", p.node)?;
                if p.weight != 1.0 {
                    write!(f, ":{}", p.weight)?;
                }
            }
            write!(f, ")")
        };
        match self {
            Node::Row(parts) => list(f, "row", parts),
            Node::Col(parts) => list(f, "col", parts),
            Node::Space => write!(f, "_"),
            Node::Slot { role, bleed } => {
                let r = if *role == Role::Hero { "H" } else { "S" };
                let b = match bleed {
                    Bleed::None => "",
                    Bleed::Outer => "^",
                    Bleed::All => "!",
                };
                write!(f, "{r}{b}")
            }
        }
    }
}

struct Parser<'a> {
    text: &'a [u8],
    at: usize,
}

impl Parser<'_> {
    fn error(&self, what: &str) -> LayoutError {
        LayoutError::Notation(format!(
            "{what} at {} in {:?}",
            self.at,
            String::from_utf8_lossy(self.text)
        ))
    }

    fn skip_space(&mut self) {
        while self.text.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }

    fn eat(&mut self, s: &str) -> bool {
        self.skip_space();
        if self.text[self.at..].starts_with(s.as_bytes()) {
            self.at += s.len();
            true
        } else {
            false
        }
    }

    fn part(&mut self) -> Result<Part, LayoutError> {
        let node = self.node()?;
        let weight = if self.eat(":") { self.number()? } else { 1.0 };
        Ok(Part { node, weight })
    }

    fn node(&mut self) -> Result<Node, LayoutError> {
        if self.eat("row(") {
            return Ok(Node::Row(self.list()?));
        }
        if self.eat("col(") {
            return Ok(Node::Col(self.list()?));
        }
        if self.eat("_") {
            return Ok(Node::Space);
        }
        let role = if self.eat("H") {
            Role::Hero
        } else if self.eat("S") {
            Role::Normal
        } else {
            return Err(self.error("expected S, H, _, row( or col("));
        };
        let bleed = if self.eat("!") {
            Bleed::All
        } else if self.eat("^") {
            Bleed::Outer
        } else {
            Bleed::None
        };
        Ok(Node::Slot { role, bleed })
    }

    fn list(&mut self) -> Result<Vec<Part>, LayoutError> {
        let mut parts = vec![self.part()?];
        while self.eat(",") {
            parts.push(self.part()?);
        }
        if !self.eat(")") {
            return Err(self.error("expected , or )"));
        }
        if parts.len() < 2 {
            return Err(self.error("a row or column needs two parts or more"));
        }
        Ok(parts)
    }

    fn number(&mut self) -> Result<f64, LayoutError> {
        self.skip_space();
        let start = self.at;
        while self
            .text
            .get(self.at)
            .is_some_and(|c| c.is_ascii_digit() || *c == b'.')
        {
            self.at += 1;
        }
        std::str::from_utf8(&self.text[start..self.at])
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|w| w.is_finite() && *w > 0.0 && *w <= 20.0)
            .ok_or_else(|| self.error("a weight is a number from above 0 to 20"))
    }
}

/// A slot of a free-form layout (a saved spread): a rectangle in the scope's trim box, 0–1 on
/// each axis (beyond 0–1 reaches into the bleed).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FreeSlot {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    #[serde(default)]
    pub hero: bool,
    /// How an album design shows the photo here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<SlotLook>,
}

/// What a layout places.
#[derive(Debug, Clone, PartialEq)]
pub enum Parts {
    /// The page (page scope) or the whole spread (spread scope).
    Whole(Node),
    /// Left and right page of a two-page spread; `None` leaves that page empty.
    Pages([Option<Node>; 2]),
    /// Free-form rectangles in the scope's trim box.
    Free(Vec<FreeSlot>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub id: String,
    pub scope: Scope,
    pub parts: Parts,
    /// Slots may cross the fold (panoramas); otherwise none does.
    pub fold: bool,
    pub photos: usize,
    /// Styles it suits; empty means every style.
    pub styles: Vec<String>,
    /// The page colour an album design sets.
    pub page: Option<Tone>,
    /// What an album design places among its photos, bottom first.
    pub decor: Vec<Decor>,
    /// The ideas an album design shows, e.g. `rise`, `quilt`: words to choose one by.
    pub patterns: Vec<String>,
}

impl Layout {
    pub fn suits(&self, style: &str) -> bool {
        self.styles.is_empty() || self.styles.iter().any(|s| s == style)
    }

    /// Whether it has a place for words.
    pub fn has_words(&self) -> bool {
        self.decor
            .iter()
            .any(|d| matches!(d.item, Item::Words { .. }))
    }

    /// Whether it is more than photo places: a page colour, decorations, or photos shown in a
    /// way of their own.
    pub fn has_look(&self) -> bool {
        let dressed = match &self.parts {
            Parts::Free(slots) => slots.iter().any(|s| s.look.is_some()),
            _ => false,
        };
        self.page.is_some() || !self.decor.is_empty() || dressed
    }
}

/// One entry of `layouts.json`, before page references are resolved.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LayoutSpec {
    pub id: String,
    pub scope: Scope,
    /// The notation, over the page (page scope) or the whole spread (spread scope).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// Spread scope, two pages: each the notation, `@id` (a page layout), `~@id` (mirrored) or
    /// `_` (empty page).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<[String; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free: Option<Vec<FreeSlot>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fold: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub styles: Vec<String>,
    /// Free layouts only: the page colour and what lies among the photos.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<Tone>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decor: Vec<Decor>,
    /// Album designs only: the ideas it shows.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub patterns: Vec<String>,
}

#[cfg(test)]
#[path = "template_tests.rs"]
mod tests;
