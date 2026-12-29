//! The bundled fonts (`assets/fonts/fonts.json`): which families a text box may use, their files,
//! and which style of a family is drawn for a weight and slant. `packages/renderer` reads the
//! same file and resolves styles the same way (`fonts.ts`).

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

const FONTS_JSON: &str = include_str!("../../../assets/fonts/fonts.json");

/// The group of the user's own families (`CustomFonts`).
pub(crate) const OWN_GROUP: &str = "own";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FontCatalog {
    /// The family of new text boxes, and the last fallback.
    pub default: String,
    /// Tried in order for characters the chosen family lacks (the Indian scripts).
    pub fallbacks: Vec<String>,
    pub families: Vec<FontFamily>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FontFamily {
    pub family: String,
    /// serif, sans, script or indic; own for the user's.
    pub group: String,
    /// A word in the family's own script, for the font picker.
    pub sample: String,
    /// Unicode ranges (`"0D00-0D7F"`) of a fallback family's script.
    #[serde(default)]
    pub ranges: Vec<String>,
    /// Style key (`400`, `400i`, `700`, `700i`) → file under `assets/fonts/`, or an own font's id.
    pub files: BTreeMap<String, String>,
}

/// The style of a family that is drawn: its key in `files`, weight and slant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontStyle {
    pub key: &'static str,
    pub weight: u16,
    pub italic: bool,
}

impl FontFamily {
    /// One of the user's own fonts, not bundled.
    pub fn is_own(&self) -> bool {
        self.group == OWN_GROUP
    }

    /// The name its `key` style has in Skia. An own font's files each have their own: the
    /// weights such files claim are not always right, and Skia would pick by them.
    pub fn face_name(&self, key: &str) -> &str {
        match self.files.get(key) {
            Some(file) if self.is_own() => file,
            _ => &self.family,
        }
    }

    /// The closest style the family has: bold from weight 600, italic only where it exists.
    pub fn style(&self, weight: u16, italic: bool) -> FontStyle {
        let bold = weight >= 600 && self.files.contains_key("700");
        let key = match (bold, italic) {
            (true, true) if self.files.contains_key("700i") => "700i",
            (true, _) => "700",
            (false, true) if self.files.contains_key("400i") => "400i",
            (false, _) => "400",
        };
        FontStyle {
            key,
            weight: if bold { 700 } else { 400 },
            italic: key.ends_with('i'),
        }
    }
}

impl FontCatalog {
    pub fn family(&self, name: &str) -> Option<&FontFamily> {
        self.families.iter().find(|f| f.family == name)
    }

    /// The family a text box is drawn in: its own when there is one, else the default.
    pub fn resolve(&self, name: &str) -> &FontFamily {
        self.family(name)
            .or_else(|| self.family(&self.default))
            .expect("the default font is bundled (tested)")
    }

    /// The families Paragraph tries, in order: the chosen one, the script fallbacks, the default.
    pub fn stack(&self, name: &str) -> Vec<&str> {
        self.faces(name, 400, false).1
    }

    /// The style text in `name` draws in, and the names Paragraph tries for it, as `stack`.
    pub fn faces(&self, name: &str, weight: u16, italic: bool) -> (FontStyle, Vec<&str>) {
        let family = self.resolve(name);
        let style = family.style(weight, italic);
        let mut stack = vec![family.face_name(style.key)];
        for f in self.fallbacks.iter().chain([&self.default]) {
            if !stack.contains(&f.as_str()) {
                stack.push(f);
            }
        }
        (style, stack)
    }
}

static FONTS: LazyLock<FontCatalog> = LazyLock::new(|| {
    serde_json::from_str(FONTS_JSON).expect("assets/fonts/fonts.json is valid (tested)")
});

pub fn fonts() -> &'static FontCatalog {
    &FONTS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalog_is_complete() {
        let c = fonts();
        assert_eq!(c.families.len(), 15);
        assert!(c.family(&c.default).is_some());
        for f in &c.fallbacks {
            assert!(c.family(f).is_some_and(|f| !f.ranges.is_empty()), "{f}");
        }
        for f in &c.families {
            assert!(f.files.contains_key("400"), "{} has a regular", f.family);
            for (key, file) in &f.files {
                assert!(["400", "400i", "700", "700i"].contains(&key.as_str()));
                let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/");
                assert!(
                    std::path::Path::new(path).join(file).is_file(),
                    "{file} exists"
                );
            }
            let licence = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/fonts")
                .join(f.files["400"].split('/').next().unwrap())
                .join("OFL.txt");
            assert!(licence.is_file(), "{} has its OFL.txt", f.family);
        }
    }

    #[test]
    fn styles_fall_back_to_what_a_family_has() {
        let c = fonts();
        let lora = c.family("Lora").unwrap();
        assert_eq!(lora.style(700, true).key, "700i");
        assert_eq!(lora.style(500, true).key, "400i");
        let vibes = c.family("Great Vibes").unwrap();
        let s = vibes.style(700, true);
        assert_eq!((s.key, s.weight, s.italic), ("400", 400, false));
        let tamil = c.family("Noto Sans Tamil").unwrap();
        assert_eq!(tamil.style(700, true).key, "700");
    }

    #[test]
    fn unknown_families_draw_in_the_default_with_fallbacks() {
        let c = fonts();
        assert_eq!(c.resolve("Comic Sans").family, "Poppins");
        let stack = c.stack("Lora");
        assert_eq!(stack.first(), Some(&"Lora"));
        assert_eq!(stack.last(), Some(&"Poppins"));
        assert_eq!(stack.len(), 10);
        assert_eq!(c.stack("Noto Sans Tamil").len(), 9);
    }
}
