//! The text op: a box's words, font, size, colour and alignment; a title on a spread without
//! photos; and new boxes placed in a spread's free space or over a photo, in a colour that
//! reads on the background.

use album_doc::{
    Background, CustomFonts, Edit, Element, PhotoFrame, Preset, Rect, Shadow, TextAlign, TextBox,
};
use album_layout::{Side, Title, free_space, title_elements, tokens_for};

use super::{Work, has_photo_frames, invalid};
use crate::design_ops::{TextLook, TextTarget};
use crate::error::Result;

const PT_PER_MM: f64 = 72.0 / 25.4;
/// Clear space kept around a new text box.
const TEXT_GAP_MM: f64 = 4.0;
/// A new caption's size when none is given.
const CAPTION_PT: f64 = 14.0;
/// Line height of new text boxes (as `TextBox::new` sets it).
const LINE: f64 = 1.2;

impl Work<'_> {
    pub(super) fn text(
        &mut self,
        spread: u32,
        target: TextTarget,
        text: Option<&str>,
        look: &TextLook,
    ) -> Result<String> {
        if let Some(font) = &look.font {
            check_font(self.fonts, font)?;
        }
        let s = self.spread_at(spread)?;
        let id = self.album.spreads[s].id;
        let n = match target {
            TextTarget::Add { at, over } => {
                return self.add_text(s, spread, at, over, text.unwrap_or(""), look);
            }
            TextTarget::First => 1,
            TextTarget::Nth(n) => n as usize,
        };
        let boxes: Vec<TextBox> = self.album.spreads[s]
            .elements
            .iter()
            .filter_map(|e| match e {
                Element::Text(t) if !t.locked => Some(t.clone()),
                _ => None,
            })
            .collect();
        if text.is_some_and(|t| t.trim().is_empty()) {
            let ids: Vec<u32> = match target {
                TextTarget::Nth(_) => vec![nth(&boxes, n, spread)?.id],
                _ => boxes.iter().map(|t| t.id).collect(),
            };
            if !ids.is_empty() {
                self.push(Edit::RemoveElements { spread: id, ids })?;
            }
            return Ok(format!("Removed the text of spread {spread}"));
        }
        if boxes.is_empty() && target == TextTarget::First {
            if has_photo_frames(&self.album, id) {
                return Err(invalid(format!(
                    "Spread {spread} has no text box: add one with text s{spread} add \"…\" at=bottom."
                )));
            }
            let words = text.ok_or_else(|| {
                invalid(format!(
                    "Spread {spread} has no text yet: give the words, text s{spread} \"Our day\"."
                ))
            })?;
            return self.add_title(id, spread, words, look);
        }
        let mut changed = nth(&boxes, n, spread)?.clone();
        if let Some(t) = text {
            changed.text = t.to_owned();
            changed.sample = false;
        }
        restyle(&mut changed, look);
        self.push(Edit::UpdateElements {
            spread: id,
            elements: vec![Element::Text(changed)],
        })?;
        Ok(format!("Changed the text of spread {spread}"))
    }

    /// A title on a spread without photos, laid out as Auto Build's title spread is.
    fn add_title(&mut self, id: u32, spread: u32, words: &str, look: &TextLook) -> Result<String> {
        let tokens = tokens_for(&self.album.style, &self.album.preset);
        let title = Title {
            text: words.to_owned(),
            subtitle: None,
        };
        let mut elements = title_elements(&self.album.preset, &tokens, &title, 0);
        if let Some(Element::Text(t)) = elements.first_mut() {
            restyle(t, look);
        }
        self.push(Edit::AddElements {
            spread: id,
            elements,
        })?;
        Ok(format!("Changed the text of spread {spread}"))
    }

    fn add_text(
        &mut self,
        s: usize,
        spread: u32,
        side: Side,
        over: bool,
        words: &str,
        look: &TextLook,
    ) -> Result<String> {
        let sp = &self.album.spreads[s];
        let id = sp.id;
        let size = look.size_pt.unwrap_or(CAPTION_PT);
        let lines = words.lines().count().max(1) as f64;
        let height = size / PT_PER_MM * LINE * lines;
        let at = side_name(side);
        let tokens = tokens_for(&self.album.style, &self.album.preset);
        let mut t = if over {
            let photo = self.photo_for_text(s, side).ok_or_else(|| {
                invalid(format!(
                    "Spread {spread} has no photo at={at} to set text over."
                ))
            })?;
            let rect = over_photo(&photo.rect, side, height, &self.album.preset).ok_or_else(|| {
                invalid(format!(
                    "That text is too big for the photo at={at} on spread {spread}: use a smaller size."
                ))
            })?;
            let mut t = TextBox::new(0, rect, words, &tokens.body_font, size);
            t.color = "#FFFFFF".into();
            t.shadow = Some(Shadow {
                dx_mm: 0.0,
                dy_mm: 0.4,
                blur_mm: 1.5,
                color: "#000000".into(),
                opacity: 0.6,
            });
            t
        } else {
            let obstacles: Vec<Rect> = sp.elements.iter().filter_map(shown_rect).collect();
            let free = free_space(&self.album.preset, &obstacles, side, TEXT_GAP_MM)
                .filter(|f| f.h >= height && f.w >= 2.0 * height)
                .ok_or_else(|| {
                    invalid(format!(
                        "No room for that text at={at} on spread {spread} (it needs {height:.0} mm): try on=photos to set it over the photos, another side, a smaller size or another layout."
                    ))
                })?;
            let y = match side {
                Side::Top => free.y,
                Side::Bottom => free.y + free.h - height,
                _ => free.y + (free.h - height) / 2.0,
            };
            let rect = Rect {
                x: free.x,
                y,
                w: free.w,
                h: height,
            };
            let mut t = TextBox::new(0, rect, words, &tokens.body_font, size);
            t.color = readable(&tokens.text_color, &sp.background);
            t
        };
        t.align = TextAlign::Center;
        restyle(&mut t, look);
        self.push(Edit::AddElements {
            spread: id,
            elements: vec![Element::Text(t)],
        })?;
        Ok(format!("Added text to spread {spread}"))
    }
}
impl Work<'_> {
    /// The largest photo on that side of the spread: on that page for left and right of a
    /// two-page spread, anywhere otherwise.
    fn photo_for_text(&self, s: usize, side: Side) -> Option<PhotoFrame> {
        let fold = self.album.preset.fold_x();
        let width = self.album.preset.spread().w;
        let middle = |f: &PhotoFrame| f.rect.x + f.rect.w / 2.0;
        self.album.spreads[s]
            .elements
            .iter()
            .filter_map(|e| match e {
                Element::Photo(f) if !f.hidden && f.photo.is_some() => Some(f),
                _ => None,
            })
            .filter(|f| match side {
                Side::Left => middle(f) < fold.unwrap_or(width / 2.0),
                Side::Right => middle(f) >= fold.unwrap_or(width / 2.0),
                _ => true,
            })
            .max_by(|a, b| (a.rect.w * a.rect.h).total_cmp(&(b.rect.w * b.rect.h)))
            .cloned()
    }
}

/// A box over the photo near that side, inside the safe area: four fifths of the photo's
/// width, its own height, kept off the photo's edge.
fn over_photo(photo: &Rect, side: Side, height: f64, preset: &Preset) -> Option<Rect> {
    let s = preset.safe_mm;
    let spread = preset.spread();
    let x0 = photo.x.max(s);
    let x1 = (photo.x + photo.w).min(spread.w - s);
    let y0 = photo.y.max(s);
    let y1 = (photo.y + photo.h).min(spread.h - s);
    let (w, h) = (x1 - x0, y1 - y0);
    if w <= 0.0 || height > h * 0.5 {
        return None;
    }
    let inset = h * 0.08;
    let y = match side {
        Side::Top => y0 + inset,
        Side::Bottom => y1 - inset - height,
        _ => y0 + (h - height) / 2.0,
    };
    Some(Rect {
        x: x0 + w * 0.1,
        y,
        w: w * 0.8,
        h: height,
    })
}

/// The nth text box (from 1).
fn nth(boxes: &[TextBox], n: usize, spread: u32) -> Result<&TextBox> {
    boxes.get(n.wrapping_sub(1)).ok_or_else(|| {
        invalid(match boxes.len() {
            0 => format!("Spread {spread} has no text box."),
            1 => format!("Spread {spread} has 1 text box, not {n}."),
            k => format!("Spread {spread} has {k} text boxes, not {n}."),
        })
    })
}

/// Applies the look; a new size scales the box's height with it, about its middle.
fn restyle(t: &mut TextBox, look: &TextLook) {
    if let Some(font) = &look.font {
        t.font.clone_from(font);
    }
    if let Some(size) = look.size_pt
        && t.size_pt > 0.0
    {
        let h = t.rect.h * size / t.size_pt;
        t.rect.y += (t.rect.h - h) / 2.0;
        t.rect.h = h;
        t.size_pt = size;
    }
    if let Some(color) = &look.color {
        t.color.clone_from(color);
    }
    if let Some(align) = look.align {
        t.align = align;
    }
}

/// Own fonts named in an error; a studio may have added hundreds.
const MAX_NAMED: usize = 30;

fn check_font(fonts: &CustomFonts, font: &str) -> Result<()> {
    let catalog = fonts.catalog();
    if catalog.family(font).is_some() {
        return Ok(());
    }
    let bundled = catalog.families.iter().filter(|f| !f.is_own());
    let names: Vec<&str> = bundled
        .chain(fonts.own().take(MAX_NAMED))
        .map(|f| f.family.as_str())
        .filter(|f| !catalog.fallbacks.iter().any(|b| b == f))
        .collect();
    Err(invalid(format!(
        "No font {font:?}. Fonts: {} (and Noto Sans for Indian scripts).",
        names.join(", ")
    )))
}

/// What a new box keeps clear of: every element that shows.
pub(super) fn shown_rect(e: &Element) -> Option<Rect> {
    match e {
        Element::Photo(f) if !f.hidden => Some(f.rect),
        Element::Text(t) if !t.hidden => Some(t.rect),
        Element::Shape(s) if !s.hidden => Some(s.rect),
        _ => None,
    }
}

/// The style's text colour, or white or near-black when that would not read on the background.
fn readable(text: &str, background: &Background) -> String {
    let ground = match background {
        Background::Color { color }
        | Background::Texture { color, .. }
        | Background::Image { color, .. } => color.as_str(),
        Background::Gradient { from, .. } => from.as_str(),
    };
    let (Some(t), Some(g)) = (luminance(text), luminance(ground)) else {
        return text.to_owned();
    };
    let contrast = (t.max(g) + 0.05) / (t.min(g) + 0.05);
    if contrast >= 3.0 {
        text.to_owned()
    } else if g < 0.4 {
        "#FFFFFF".into()
    } else {
        "#151417".into()
    }
}

/// Relative luminance of `#RRGGBB` (WCAG).
fn luminance(hex: &str) -> Option<f64> {
    let v = u32::from_str_radix(hex.strip_prefix('#')?, 16).ok()?;
    let channel = |shift: u32| {
        let c = f64::from((v >> shift) & 255) / 255.0;
        if c <= 0.039_28 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    Some(0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0))
}

pub(super) fn side_name(side: Side) -> &'static str {
    match side {
        Side::Top => "top",
        Side::Bottom => "bottom",
        Side::Left => "left",
        Side::Right => "right",
        Side::Middle => "middle",
    }
}
