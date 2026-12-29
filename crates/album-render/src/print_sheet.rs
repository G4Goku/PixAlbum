//! Printable contact sheets: pages of A4 or A3 with small pictures (an album's spreads, or
//! photos) in a grid, a line of text under each, a title above and the studio and page number
//! below. The same `draw_page` draws on the PDF's canvas and on a raster one (goldens). Sizes
//! are in points. Pictures go into the PDF as small JPEGs and the text as text, so names can
//! be searched and copied. (`sheet` draws Claude's contact sheets.)

use std::io::Write;

use skia_safe::textlayout::TextAlign;
use skia_safe::{
    Canvas, Color, FilterMode, Image, MipmapMode, Paint, PaintStyle, Rect, SamplingOptions, pdf,
    surfaces,
};

use crate::{Fonts, RenderError, decode, encode_jpeg};

const PT_PER_MM: f32 = 72.0 / 25.4;
/// The empty edge of a page: what office printers cannot print, and a little more.
const MARGIN: f32 = 12.0 * PT_PER_MM;
/// Room for the title above the pictures and for the line below them.
const HEADER: f32 = 28.0;
const FOOTER: f32 = 22.0;
/// Room for a picture's label, under it.
const LABEL: f32 = 15.0;
const GAP: f32 = 11.0;
/// Pictures spread out to fill the page, but never further apart than this.
const MOST_GAP: f32 = 26.0;
/// Pictures are kept at this resolution on paper.
const DPI: f32 = 200.0;
const QUALITY: u32 = 86;
const INK: Color = Color::from_rgb(0x22, 0x20, 0x24);
const QUIET: Color = Color::from_rgb(0x77, 0x72, 0x7A);
const EDGE: Color = Color::from_rgb(0xD5, 0xD1, 0xD6);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paper {
    A4,
    A3,
}

impl Paper {
    /// Upright, in points.
    fn size(self) -> (f32, f32) {
        let (w, h) = match self {
            Paper::A4 => (210.0, 297.0),
            Paper::A3 => (297.0, 420.0),
        };
        (w * PT_PER_MM, h * PT_PER_MM)
    }
}

/// A page and where its pictures go, in reading order; each one's label goes under its box.
#[derive(Debug, Clone, PartialEq)]
pub struct PageLayout {
    pub width: f32,
    pub height: f32,
    pub cells: Vec<Rect>,
}

/// The page, upright or on its side, that shows at least `at_least` pictures of `aspect`
/// (width Ã· height) largest; when there is room for more rows of them, it has them.
pub fn page_layout(paper: Paper, aspect: f32, at_least: usize) -> PageLayout {
    let (short, long) = paper.size();
    let at_least = at_least.max(1);
    let mut best: Option<(f32, PageLayout)> = None;
    for (width, height) in [(short, long), (long, short)] {
        let room_w = width - 2.0 * MARGIN;
        let room_h = height - 2.0 * MARGIN - HEADER - FOOTER;
        for cols in 1..=at_least {
            let rows = at_least.div_ceil(cols);
            let most_w = (room_w - GAP * (cols - 1) as f32) / cols as f32;
            let most_h = (room_h - GAP * (rows - 1) as f32) / rows as f32 - LABEL;
            let w = most_w.min(most_h * aspect);
            if w <= 0.0 || best.as_ref().is_some_and(|(b, _)| w <= *b + 0.01) {
                continue;
            }
            let h = w / aspect;
            let rows = (((room_h + GAP + 0.01) / (h + LABEL + GAP)).floor() as usize).max(rows);
            let gap = |room: f32, n: usize, size: f32| match n {
                1 => 0.0,
                _ => ((room - size * n as f32) / (n - 1) as f32).clamp(GAP, MOST_GAP),
            };
            let (gap_x, gap_y) = (gap(room_w, cols, w), gap(room_h, rows, h + LABEL));
            let used = w * cols as f32 + gap_x * (cols - 1) as f32;
            let left = (width - used) / 2.0;
            let top = MARGIN + HEADER;
            let cells = (0..rows * cols)
                .map(|i| {
                    let x = left + (i % cols) as f32 * (w + gap_x);
                    let y = top + (i / cols) as f32 * (h + LABEL + gap_y);
                    Rect::from_xywh(x, y, w, h)
                })
                .collect();
            best = Some((
                w,
                PageLayout {
                    width,
                    height,
                    cells,
                },
            ));
        }
    }
    best.map_or(
        PageLayout {
            width: short,
            height: long,
            cells: Vec::new(),
        },
        |(_, layout)| layout,
    )
}

/// How many pixels wide a picture of `aspect` fitted in `cell` is kept.
pub fn picture_width(cell: Rect, aspect: f32) -> u32 {
    let w = cell.width().min(cell.height() * aspect);
    (w / 72.0 * DPI).round().max(1.0) as u32
}

/// `image` made ready for `cell`: whole, at the resolution kept, as a JPEG the PDF takes as it
/// is.
pub fn picture(image: &Image, cell: Rect) -> Result<Image, RenderError> {
    let (iw, ih) = (image.width() as f32, image.height() as f32);
    let w = picture_width(cell, iw / ih).min(image.width() as u32) as i32;
    let h = ((w as f32 * ih / iw).round() as i32).max(1);
    let mut surface = surfaces::raster_n32_premul((w, h)).ok_or(RenderError::Surface(w, h))?;
    let canvas = surface.canvas();
    canvas.clear(Color::WHITE);
    let dst = Rect::from_wh(w as f32, h as f32);
    let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear);
    canvas.draw_image_rect_with_sampling_options(image, None, dst, sampling, &Paint::default());
    encode_jpeg(&surface.image_snapshot(), QUALITY)
        .and_then(|jpeg| decode(&jpeg))
        .ok_or(RenderError::Surface(w, h))
}

/// One picture of a page; without an image, its box is left empty, with "No preview" in it.
pub struct Cell {
    pub label: String,
    pub picture: Option<Image>,
}

/// The words around the pictures.
#[derive(Debug, Clone, Copy)]
pub struct PageText<'a> {
    pub title: &'a str,
    pub studio: Option<&'a str>,
    /// From 1.
    pub page: usize,
    pub pages: usize,
}

/// Draws one page on `canvas`, in points.
pub fn draw_page(
    canvas: &Canvas,
    layout: &PageLayout,
    text: &PageText,
    cells: &[Cell],
    fonts: &Fonts,
) {
    let room = layout.width - 2.0 * MARGIN;
    let line = |words: &str, size: f32, bold: bool, color: Color, align: TextAlign, at: Rect| {
        if let Some(p) = fonts.line(words, size, bold, color, align, at.width()) {
            p.paint(canvas, (at.left, at.top));
        }
    };
    let title = Rect::from_xywh(MARGIN, MARGIN - 4.0, room, HEADER);
    line(text.title, 13.0, true, INK, TextAlign::Left, title);
    let footer = layout.height - MARGIN - 9.0;
    let half = Rect::from_xywh(MARGIN, footer, room * 0.7, FOOTER);
    line(
        text.studio.unwrap_or_default(),
        8.0,
        false,
        QUIET,
        TextAlign::Left,
        half,
    );
    let number = format!("Page {} of {}", text.page, text.pages);
    let right = Rect::from_xywh(MARGIN + room * 0.7, footer, room * 0.3, FOOTER);
    line(&number, 8.0, false, QUIET, TextAlign::Right, right);

    let mut edge = Paint::default();
    edge.set_anti_alias(true);
    edge.set_style(PaintStyle::Stroke);
    edge.set_stroke_width(0.4);
    edge.set_color(EDGE);
    let sampling = SamplingOptions::new(FilterMode::Linear, MipmapMode::Linear);
    for (cell, &at) in cells.iter().zip(&layout.cells) {
        if let Some(image) = &cell.picture {
            let dst = fitted(at, image.width() as f32 / image.height() as f32);
            canvas.draw_image_rect_with_sampling_options(
                image,
                None,
                dst,
                sampling,
                &Paint::default(),
            );
            canvas.draw_rect(dst, &edge);
        } else {
            canvas.draw_rect(at, &edge);
            let middle = Rect::from_xywh(at.left, at.center_y() - 6.0, at.width(), 12.0);
            line("No preview", 7.0, false, QUIET, TextAlign::Center, middle);
        }
        let under = Rect::from_xywh(at.left, at.bottom + 2.5, at.width(), LABEL);
        line(&cell.label, 7.5, false, INK, TextAlign::Center, under);
    }
}

/// The largest box of `aspect` in the middle of `cell`.
fn fitted(cell: Rect, aspect: f32) -> Rect {
    let w = cell.width().min(cell.height() * aspect);
    let h = w / aspect;
    Rect::from_xywh(cell.center_x() - w / 2.0, cell.center_y() - h / 2.0, w, h)
}

/// Writes a PDF of `pages` pages of `layout`'s size to `out`, page by page; `page` draws each
/// (from 0). An error from it stops the file there.
pub fn write_pdf<E>(
    out: &mut impl Write,
    title: &str,
    layout: &PageLayout,
    pages: usize,
    mut page: impl FnMut(usize, &Canvas) -> Result<(), E>,
) -> Result<(), E> {
    let about = pdf::Metadata {
        title: title.to_owned(),
        creator: "PixAlbum".to_owned(),
        ..Default::default()
    };
    let mut document = pdf::new_document(out, Some(&about));
    for i in 0..pages {
        let mut open = document.begin_page((layout.width, layout.height), None);
        let drawn = page(i, open.canvas());
        document = open.end_page();
        if let Err(e) = drawn {
            document.abort();
            return Err(e);
        }
    }
    document.close();
    Ok(())
}

#[cfg(test)]
mod tests {
    use skia_safe::Contains;

    use super::*;

    fn check(layout: &PageLayout, at_least: usize) {
        assert!(layout.cells.len() >= at_least);
        let page = Rect::from_ltrb(
            MARGIN - 0.1,
            MARGIN + HEADER - 0.1,
            layout.width - MARGIN + 0.1,
            layout.height - MARGIN - FOOTER + 0.1,
        );
        let boxes: Vec<Rect> = layout
            .cells
            .iter()
            .map(|c| Rect::from_ltrb(c.left, c.top, c.right, c.bottom + LABEL))
            .collect();
        for (i, a) in boxes.iter().enumerate() {
            assert!(page.contains(*a), "{a:?} leaves the page {page:?}");
            for b in &boxes[i + 1..] {
                assert!(!a.intersects(*b), "{a:?} meets {b:?}");
            }
        }
    }

    #[test]
    fn pictures_stay_on_the_page_and_apart() {
        for paper in [Paper::A4, Paper::A3] {
            for aspect in [0.7, 1.0, 1.5, 2.0, 2.5] {
                for at_least in [1, 2, 8, 12, 18, 20, 35] {
                    check(&page_layout(paper, aspect, at_least), at_least);
                }
            }
        }
    }

    #[test]
    fn the_page_turns_to_show_pictures_largest() {
        // One wide spread fills a page on its side; two go one over the other, upright.
        let one = page_layout(Paper::A4, 2.0, 1);
        assert!(one.width > one.height);
        let two = page_layout(Paper::A4, 2.0, 2);
        assert!(two.width < two.height);
        assert_eq!(two.cells.len(), 2);
        assert!((two.width - 595.28).abs() < 0.1 && (two.height - 841.89).abs() < 0.1);
    }

    #[test]
    fn a3_and_fewer_pictures_are_larger() {
        let w = |paper, n| page_layout(paper, 2.0, n).cells[0].width();
        assert!(w(Paper::A3, 8) > w(Paper::A4, 8) * 1.3);
        assert!(w(Paper::A4, 2) > w(Paper::A4, 8) && w(Paper::A4, 8) > w(Paper::A4, 18));
    }
}
