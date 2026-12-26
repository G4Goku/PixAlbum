//! Ornaments and foils (`assets/ornaments/ornaments.json`): vector art drawn by a shape of kind
//! `Ornament`, and the metal foils any shape may be painted with. The art is our own, written by
//! `examples/make_ornaments.rs`; `packages/renderer` reads the same file.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use specta::Type;

const ORNAMENTS_JSON: &str = include_str!("../../../assets/ornaments/ornaments.json");

/// A metal foil, in place of a shape's fill colour (a line's stroke colour).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Foil {
    Gold,
    RoseGold,
    Silver,
}

impl Foil {
    pub const ALL: [Foil; 3] = [Foil::Gold, Foil::RoseGold, Foil::Silver];

    /// Its name in ops and messages: gold, rose-gold, silver.
    pub fn word(self) -> &'static str {
        match self {
            Foil::Gold => "gold",
            Foil::RoseGold => "rose-gold",
            Foil::Silver => "silver",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrnamentCatalog {
    /// Each foil's dark, mid and light colour (`#RRGGBB`).
    pub foils: Foils,
    pub ornaments: Vec<Ornament>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Foils {
    pub gold: [String; 3],
    pub rose_gold: [String; 3],
    pub silver: [String; 3],
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ornament {
    /// Kebab-case, kept in album files: never renamed.
    pub id: String,
    pub name: String,
    pub pack: Pack,
    pub kind: OrnamentKind,
    /// The art's own box, `[w, h]`; for a strip, one tile.
    pub view: [f64; 2],
    /// SVG path data in the view's coordinates, filled non-zero (holes wind the other way).
    pub d: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pack {
    Mandala,
    Floral,
    Film,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OrnamentKind {
    /// Drawn to fit its box, keeping its proportions, centred.
    Art,
    /// A tile repeated along the box's width at the box's height, stretched to end exactly.
    Strip,
}

static CATALOG: LazyLock<OrnamentCatalog> = LazyLock::new(|| {
    serde_json::from_str(ORNAMENTS_JSON).expect("assets/ornaments/ornaments.json is valid")
});

/// The bundled ornaments and foils.
pub fn ornaments() -> &'static OrnamentCatalog {
    &CATALOG
}

impl OrnamentCatalog {
    pub fn get(&self, id: &str) -> Option<&Ornament> {
        self.ornaments.iter().find(|o| o.id == id)
    }

    /// The foil's dark, mid and light colours.
    pub fn foil(&self, foil: Foil) -> &[String; 3] {
        match foil {
            Foil::Gold => &self.foils.gold,
            Foil::RoseGold => &self.foils.rose_gold,
            Foil::Silver => &self.foils.silver,
        }
    }

    /// Every id, comma-separated, for messages.
    pub fn ids(&self) -> String {
        let ids: Vec<&str> = self.ornaments.iter().map(|o| o.id.as_str()).collect();
        ids.join(", ")
    }
}

/// How many tiles a strip `w` long and `h` high draws: whole tiles at the box's height,
/// at least one.
pub fn strip_tiles(view: [f64; 2], w: f64, h: f64) -> u32 {
    let tile = view[0] * h / view[1];
    if !tile.is_finite() || tile <= 0.0 || !w.is_finite() {
        return 1;
    }
    (w / tile).round().clamp(1.0, 2_000.0) as u32
}

#[cfg(test)]
#[path = "ornament_tests.rs"]
mod tests;
