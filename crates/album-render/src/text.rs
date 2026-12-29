//! Text boxes: Skia Paragraph with the bundled fonts (`assets/fonts/fonts.json`) and the user's
//! own, never those installed on the computer; wrapped to the box width and drawn from its
//! top-left, never clipped. `packages/renderer/src/text.ts`
//! builds the same paragraph with CanvasKit.

use std::path::Path;

use album_doc::{CustomFonts, FontCatalog, FontFamily, TextAlign, TextBox, fonts, prepare_font};
use skia_safe::font::Edging;
use skia_safe::font_style::{Slant, Weight, Width};
use skia_safe::textlayout::{
    FontCollection, Paragraph, ParagraphBuilder, ParagraphStyle, TextAlign as Align, TextStyle,
    TypefaceFontProvider,
};
use skia_safe::{Canvas, Color, Data, Font, FontMgr, FontStyle, Paint};

use crate::RenderError;
use crate::color::color4f;

/// Paragraph works in hundredths of a millimetre: FreeType (CanvasKit) keeps font sizes in 1/64
/// units, so finer units keep its advances within 0.005 mm of DirectWrite's over a line.
pub const UNITS_PER_MM: f32 = 100.0;
/// Millimetres in a typographic point.
pub const MM_PER_PT: f64 = 25.4 / 72.0;

/// The fonts ready for Paragraph. With none loaded, text is left out of the picture.
pub struct Fonts {
    collection: Option<FontCollection>,
    catalog: FontCatalog,
}

/// Whether Skia can draw the font file `bytes`: it opens and has glyphs for a letter of Latin or
/// of a script the bundled fallbacks cover.
pub fn font_opens(bytes: &[u8]) -> bool {
    let Some(face) = FontMgr::new().new_from_data(Data::new_copy(bytes), None) else {
        return false;
    };
    ['a', 'A', 'അ', 'அ', 'अ', 'అ', 'ಅ', 'অ', 'અ', 'ਅ', '&']
        .iter()
        .any(|&c| face.unichar_to_glyph(c as i32) != 0)
}

impl Fonts {
    pub fn none() -> Self {
        Self {
            collection: None,
            catalog: fonts().clone(),
        }
    }

    /// Reads every bundled font from `dir` (`assets/fonts` in the repository or the app).
    pub fn load(dir: &Path) -> Result<Self, RenderError> {
        Self::load_with(dir, &CustomFonts::bundled())
    }

    /// Reads the bundled fonts from `dir` and every own font of `custom`
    /// (`CustomFonts::for_album` leaves only those an album needs). An own font that cannot be
    /// read is left out: its text draws in the default font.
    pub fn load_with(dir: &Path, custom: &CustomFonts) -> Result<Self, RenderError> {
        skia_safe::icu::init();
        let mgr = FontMgr::new();
        let mut provider = TypefaceFontProvider::new();
        for family in &fonts().families {
            for file in family.files.values() {
                let bytes = std::fs::read(dir.join(file))
                    .map_err(|e| RenderError::Font(format!("{file}: {e}")))?;
                let face = mgr
                    .new_from_data(Data::new_copy(&bytes), None)
                    .ok_or_else(|| RenderError::Font(format!("{file} is not a font")))?;
                provider.register_typeface(face, family.family.as_str());
            }
        }
        let mut catalog = custom.catalog().clone();
        catalog.families.retain(|family| {
            !family.is_own() || add_own(&mgr, &mut provider, family, custom).is_some()
        });
        let mut collection = FontCollection::new();
        collection.set_default_font_manager(Some(provider.into()), None);
        Ok(Self {
            collection: Some(collection),
            catalog,
        })
    }

    /// The bundled sans (Poppins Bold) at `px`, for labels drawn over pictures such as contact
    /// sheet tags. `None` without fonts.
    pub fn label_font(&self, px: f32) -> Option<Font> {
        let mut collection = self.collection.clone()?;
        let face = collection
            .find_typefaces(&["Poppins"], FontStyle::bold())
            .into_iter()
            .next()?;
        let mut font = Font::from_typeface(face, px);
        font.set_edging(Edging::AntiAlias);
        Some(font)
    }

    /// `text` on one line `width` wide, in the canvas's units, in the bundled sans with the
    /// fallbacks for Indian scripts. Text too long is made smaller, to two thirds of `size`;
    /// longer still, it ends in "…". `None` without fonts or text.
    pub fn line(
        &self,
        text: &str,
        size: f32,
        bold: bool,
        color: Color,
        align: Align,
        width: f32,
    ) -> Option<Paragraph> {
        let collection = self.collection.as_ref()?;
        if text.is_empty() {
            return None;
        }
        let lay_out = |size: f32| {
            let mut ts = TextStyle::new();
            ts.set_color(color);
            ts.set_font_families(&fonts().stack("Poppins"));
            ts.set_font_size(size);
            ts.set_font_style(if bold {
                FontStyle::bold()
            } else {
                FontStyle::normal()
            });
            let mut style = ParagraphStyle::new();
            style.set_text_align(align);
            style.set_max_lines(1);
            style.set_ellipsis("…");
            style.turn_hinting_off();
            style.set_apply_rounding_hack(false);
            style.set_text_style(&ts);
            let mut builder = ParagraphBuilder::new(&style, collection.clone());
            builder.push_style(&ts);
            builder.add_text(text);
            let mut paragraph = builder.build();
            paragraph.layout(width);
            paragraph
        };
        let paragraph = lay_out(size);
        let wide = paragraph.max_intrinsic_width();
        if wide <= width {
            return Some(paragraph);
        }
        Some(lay_out(size * (width / wide * 0.99).max(2.0 / 3.0)))
    }

    /// The box's text laid out to its width, in layout units; `paint` overrides the colour
    /// (shadows). `None` without fonts or text.
    pub fn paragraph(&self, t: &TextBox, paint: Option<&Paint>) -> Option<Paragraph> {
        let collection = self.collection.as_ref()?;
        if t.text.is_empty() {
            return None;
        }
        let (face, families) = self.catalog.faces(&t.font, t.weight, t.italic);
        let k = f64::from(UNITS_PER_MM);
        let mut ts = TextStyle::new();
        ts.set_color(color4f(&t.color, 1.0).to_color());
        if let Some(paint) = paint {
            ts.set_foreground_paint(paint);
        }
        ts.set_font_families(&families);
        ts.set_font_size((t.size_pt * MM_PER_PT * k) as f32);
        ts.set_font_style(FontStyle::new(
            Weight::from(i32::from(face.weight)),
            Width::NORMAL,
            if face.italic {
                Slant::Italic
            } else {
                Slant::Upright
            },
        ));
        ts.set_letter_spacing((t.letter_spacing * MM_PER_PT * k) as f32);
        ts.set_height(t.line_height as f32);
        ts.set_height_override(true);
        ts.set_half_leading(true);
        let mut style = ParagraphStyle::new();
        style.set_text_align(match t.align {
            TextAlign::Left => Align::Left,
            TextAlign::Center => Align::Center,
            TextAlign::Right => Align::Right,
        });
        style.turn_hinting_off();
        style.set_apply_rounding_hack(false);
        style.set_text_style(&ts);
        let mut builder = ParagraphBuilder::new(&style, collection.clone());
        builder.push_style(&ts);
        builder.add_text(&t.text);
        let mut paragraph = builder.build();
        paragraph.layout(t.rect.w as f32 * UNITS_PER_MM);
        Some(paragraph)
    }

    /// Draws the box's text with its top-left at the origin (millimetres).
    pub fn draw(&self, canvas: &Canvas, t: &TextBox, paint: Option<&Paint>) {
        if let Some(paragraph) = self.paragraph(t, paint) {
            canvas.save();
            canvas.scale((1.0 / UNITS_PER_MM, 1.0 / UNITS_PER_MM));
            paragraph.paint(canvas, (0.0, 0.0));
            canvas.restore();
        }
    }

    /// The height the text needs, in millimetres (0 without fonts or text).
    pub fn height_mm(&self, t: &TextBox) -> f64 {
        self.measure(t).map_or(0.0, |m| m.height_mm)
    }

    /// The laid-out text: height, longest line and line count (`None` without fonts or text).
    pub fn measure(&self, t: &TextBox) -> Option<TextMetrics> {
        let p = self.paragraph(t, None)?;
        Some(TextMetrics {
            height_mm: f64::from(p.height() / UNITS_PER_MM),
            width_mm: f64::from(p.longest_line() / UNITS_PER_MM),
            lines: p.line_number(),
        })
    }
}

/// Gives Skia the files of an own `family`, each under its own name (`FontFamily::face_name`);
/// `None` when one cannot be read.
fn add_own(
    mgr: &FontMgr,
    provider: &mut TypefaceFontProvider,
    family: &FontFamily,
    custom: &CustomFonts,
) -> Option<()> {
    let mut faces = Vec::new();
    for id in family.files.values() {
        let mut bytes = std::fs::read(custom.path(id)?).ok()?;
        prepare_font(&mut bytes);
        faces.push((mgr.new_from_data(Data::new_copy(&bytes), None)?, id));
    }
    for (face, id) in faces {
        provider.register_typeface(face, id.as_str());
    }
    Some(())
}

/// What a laid-out text box measures; the editor checks its layout against these.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextMetrics {
    pub height_mm: f64,
    pub width_mm: f64,
    pub lines: usize,
}
