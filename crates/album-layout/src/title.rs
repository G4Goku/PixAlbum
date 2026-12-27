//! The title spread Auto Build opens an album with: the title (names, or the album's name) and
//! an optional line under it, centred on the right page, in the style's fonts. Plain text boxes,
//! so the user edits them like any other.

use album_doc::{Element, Preset, Rect, TextAlign, TextBox};

use crate::style::Tokens;

const PT_PER_MM: f64 = 72.0 / 25.4;
/// The title's letters are this share of the page height...
const TITLE_SHARE: f64 = 0.075;
/// ...unless it is long: a letter is about this wide (in ems) on average, and the line keeps to
/// `WIDTH_SHARE` of the page.
const EM_PER_CHAR: f64 = 0.5;
const WIDTH_SHARE: f64 = 0.8;
/// The line under the title, as a share of the title's size.
const SUBTITLE_SHARE: f64 = 0.34;
/// Where the title's middle sits, from the top of the page.
const TITLE_MIDDLE: f64 = 0.46;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Title {
    pub text: String,
    /// A line under it, such as the day.
    pub subtitle: Option<String>,
}

/// The title spread's text boxes, with ids from `next_id` on.
pub fn title_elements(
    preset: &Preset,
    tokens: &Tokens,
    title: &Title,
    next_id: u32,
) -> Vec<Element> {
    let page = preset.page;
    let left = if preset.pages_per_spread >= 2 {
        page.w
    } else {
        0.0
    };
    let width = (page.w * WIDTH_SHARE)
        .min(page.w - 2.0 * preset.safe_mm)
        .max(page.w * 0.5);
    let x = left + (page.w - width) / 2.0;
    let chars = title.text.chars().count().max(1) as f64;
    let size_mm = (page.h * TITLE_SHARE).min(width / (EM_PER_CHAR * chars));
    let line_mm = size_mm * 1.2;
    let y = (page.h * TITLE_MIDDLE - line_mm / 2.0).max(preset.safe_mm);
    let mut out = vec![Element::Text(text_box(
        next_id,
        Rect {
            x,
            y,
            w: width,
            h: line_mm,
        },
        &title.text,
        &tokens.title_font,
        size_mm,
        tokens,
    ))];
    if let Some(sub) = title
        .subtitle
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let sub_mm = size_mm * SUBTITLE_SHARE;
        let mut t = text_box(
            next_id + 1,
            Rect {
                x,
                y: y + line_mm + size_mm * 0.4,
                w: width,
                h: sub_mm * 1.2,
            },
            sub,
            &tokens.body_font,
            sub_mm,
            tokens,
        );
        t.letter_spacing = (sub_mm * PT_PER_MM * 0.08 * 10.0).round() / 10.0;
        out.push(Element::Text(t));
    }
    out
}

pub(crate) fn text_box(
    id: u32,
    rect: Rect,
    text: &str,
    font: &str,
    size_mm: f64,
    tokens: &Tokens,
) -> TextBox {
    let size_pt = (size_mm * PT_PER_MM * 10.0).round() / 10.0;
    let mut t = TextBox::new(id, rect, text, font, size_pt);
    t.align = TextAlign::Center;
    t.color = tokens.text_color.clone();
    t
}

#[cfg(test)]
mod tests {
    use album_doc::builtin_presets;

    use super::*;
    use crate::style::tokens_for;

    fn boxes(preset: &Preset, title: &Title) -> Vec<TextBox> {
        let tokens = tokens_for("royal-heritage", preset);
        title_elements(preset, &tokens, title, 10)
            .into_iter()
            .map(|e| match e {
                Element::Text(t) => t,
                other => panic!("not text: {other:?}"),
            })
            .collect()
    }

    #[test]
    fn title_sits_on_the_right_page_inside_the_safe_area() {
        let title = Title {
            text: "Anjali & Rahul".into(),
            subtitle: Some("24 December 2026".into()),
        };
        for preset in builtin_presets() {
            let b = boxes(preset, &title);
            assert_eq!(b.len(), 2, "{}", preset.id);
            let tokens = tokens_for("royal-heritage", preset);
            assert_eq!(b[0].font, tokens.title_font);
            assert_eq!(b[1].font, tokens.body_font);
            assert_eq!((b[0].id, b[1].id), (10, 11));
            let page = preset.page;
            let left = if preset.pages_per_spread >= 2 {
                page.w
            } else {
                0.0
            };
            for t in &b {
                let r = t.rect;
                assert!(r.x >= left + preset.safe_mm - 1e-6, "{}: {r:?}", preset.id);
                assert!(
                    r.x + r.w <= left + page.w - preset.safe_mm + 1e-6,
                    "{}",
                    preset.id
                );
                assert!(
                    r.y >= preset.safe_mm && r.y + r.h <= page.h - preset.safe_mm,
                    "{}",
                    preset.id
                );
                assert!(
                    ((r.x + r.w / 2.0) - (left + page.w / 2.0)).abs() < 1e-6,
                    "centred"
                );
            }
            assert!(b[1].size_pt < b[0].size_pt / 2.0);
        }
    }

    #[test]
    fn long_titles_get_smaller_and_single_pages_are_centred() {
        let preset = builtin_presets()
            .iter()
            .find(|p| p.id == "square-12")
            .unwrap();
        let short = boxes(
            preset,
            &Title {
                text: "Anu & Ravi".into(),
                subtitle: None,
            },
        );
        let long = boxes(
            preset,
            &Title {
                text: "Lakshmi Priya Ramachandran & Venkatesh".into(),
                subtitle: Some("  ".into()),
            },
        );
        assert_eq!(
            (short.len(), long.len()),
            (1, 1),
            "a blank subtitle is left out"
        );
        assert!(long[0].size_pt < short[0].size_pt);
        let mut single = preset.clone();
        single.pages_per_spread = 1;
        let b = boxes(
            &single,
            &Title {
                text: "Anu & Ravi".into(),
                subtitle: None,
            },
        );
        assert!(((b[0].rect.x + b[0].rect.w / 2.0) - single.page.w / 2.0).abs() < 1e-6);
    }
}
