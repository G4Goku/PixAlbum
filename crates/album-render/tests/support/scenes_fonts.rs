//! The own-fonts scene: spread 21 (text in one of the user's fonts, regular and bold, with a
//! Malayalam word from the fallbacks, a style it lacks, a shadow, and a font that is missing).
//! The font is Playfair Display under another name: `goldens.rs` makes the files, the parity
//! test reads `ownFonts` in the manifest.

use album_doc::{Element, TextAlign};

use super::{Builder, color, rect, shadow};

/// The scene's own family.
pub const OWN_FAMILY: &str = "Nila Test";

pub(super) fn own_fonts(b: &mut Builder, index: usize) {
    let mut names = b.text(rect(8.0, 6.0, 64.0, 14.0), "Asha & Nila", OWN_FAMILY, 28.0);
    names.shadow = shadow(1.0);
    let mut bold = b.text(
        rect(8.0, 24.0, 64.0, 20.0),
        "Bold, wrapped over two lines",
        OWN_FAMILY,
        18.0,
    );
    bold.weight = 700;
    bold.align = TextAlign::Center;
    let mixed = b.text(
        rect(88.0, 6.0, 64.0, 12.0),
        "The day വിവാഹം 2026",
        OWN_FAMILY,
        16.0,
    );
    let mut lacks = b.text(
        rect(88.0, 22.0, 64.0, 12.0),
        "It has no italic",
        OWN_FAMILY,
        16.0,
    );
    lacks.italic = true;
    let missing = b.text(
        rect(88.0, 38.0, 64.0, 12.0),
        "A missing font",
        "Gone Test",
        16.0,
    );
    b.set(
        index,
        color("#F7F1EB"),
        [names, bold, mixed, lacks, missing]
            .into_iter()
            .map(Element::Text)
            .collect(),
    );
}
