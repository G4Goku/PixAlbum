//! An album as a few words a spread, for `build`, `edit` and `view`:
//! ```text
//! album a1b2 Anjali & Rahul · square-12 · royal-heritage · 16 spreads · 80 photos
//! s1 title "Anjali & Rahul"
//! s2 Getting ready: p0101 p0107 p0115
//! s3 p0120 p0121 [1 empty] [2 ornaments]
//! ```
//! Chapters are named where they start; photos are in reading order (page by page, then top
//! to bottom, then left to right).

use std::collections::HashSet;

use album_doc::{Album, Element, ShapeKind, Spread};
use album_library::TITLE;

use crate::text::photo_id;

/// Most spreads one outline lists; the rest are named as a range to ask for.
pub const MAX_SPREADS: usize = 60;
/// Text on a spread is cut after this many characters.
const MAX_TEXT: usize = 30;

/// The album's first line.
pub fn header(album: &Album) -> String {
    let photos: HashSet<u32> = album
        .spreads
        .iter()
        .flat_map(|s| photos(s, album))
        .collect();
    let n = album.spreads.len();
    format!(
        "album {} {} · {} · {} · {n} spread{} · {} photo{}",
        album.id,
        album.name,
        album.preset.id,
        album.style,
        if n == 1 { "" } else { "s" },
        photos.len(),
        if photos.len() == 1 { "" } else { "s" },
    )
}

/// The header and a line for each of `numbers` (spread numbers from 1; empty: all), at most
/// [`MAX_SPREADS`] of them.
pub fn outline(album: &Album, numbers: &[u32]) -> String {
    let all: Vec<u32> = (1..=album.spreads.len() as u32).collect();
    let numbers = if numbers.is_empty() { &all } else { numbers };
    let mut out = header(album);
    for &n in numbers.iter().take(MAX_SPREADS) {
        out.push('\n');
        out.push_str(&line(album, n));
    }
    if numbers.len() > MAX_SPREADS {
        let next = numbers[MAX_SPREADS];
        let last = numbers[numbers.len() - 1];
        out.push_str(&format!(
            "\n{} more: view spreads={next}-{last}",
            numbers.len() - MAX_SPREADS
        ));
    }
    out
}

/// Spread `n` (from 1) in a few words.
pub fn line(album: &Album, n: u32) -> String {
    let i = n as usize - 1;
    let Some(spread) = album.spreads.get(i) else {
        return format!("s{n} (no such spread)");
    };
    let mut words = vec![format!("s{n}")];
    if spread.template.as_deref() == Some(TITLE) {
        words.push("title".into());
    } else if let Some(chapter) = &spread.chapter {
        let starts = i == 0 || album.spreads[i - 1].chapter.as_ref() != Some(chapter);
        if starts {
            words.push(format!("{chapter}:"));
        }
    }
    words.extend(
        photos(spread, album)
            .into_iter()
            .map(|id| photo_id(id.into())),
    );
    let empty = spread
        .elements
        .iter()
        .filter(|e| matches!(e, Element::Photo(f) if f.photo.is_none()))
        .count();
    if empty > 0 {
        words.push(format!("[{empty} empty]"));
    }
    for text in spread.elements.iter().filter_map(|e| match e {
        Element::Text(t) if !t.text.trim().is_empty() => Some(t),
        _ => None,
    }) {
        let shown = cut(&text.text);
        // A design's sample words do not print until they are changed.
        words.push(if text.sample {
            format!("[sample \"{shown}\"]")
        } else {
            format!("\"{shown}\"")
        });
    }
    let ornaments = spread
        .elements
        .iter()
        .filter(|e| matches!(e, Element::Shape(s) if s.shape == ShapeKind::Ornament))
        .count();
    if ornaments > 0 {
        let s = if ornaments == 1 { "" } else { "s" };
        words.push(format!("[{ornaments} ornament{s}]"));
    }
    if words.len() == 1 {
        words.push("blank".into());
    }
    words.join(" ")
}

/// The spread's photos in reading order: page by page, then rows of about 1 cm, then across.
fn photos(spread: &Spread, album: &Album) -> Vec<u32> {
    let page_w = album.preset.page.w.max(1.0);
    let mut placed: Vec<((i64, i64, i64), u32)> = spread
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::Photo(f) => f.photo.as_ref().map(|p| {
                let cx = f.rect.x + f.rect.w / 2.0;
                let page = (cx / page_w).floor() as i64;
                (
                    (page, (f.rect.y / 10.0).round() as i64, f.rect.x as i64),
                    p.id,
                )
            }),
            _ => None,
        })
        .collect();
    placed.sort_by_key(|(key, _)| *key);
    placed.into_iter().map(|(_, id)| id).collect()
}

/// One line, at most [`MAX_TEXT`] characters.
fn cut(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= MAX_TEXT {
        flat
    } else {
        let mut short: String = flat.chars().take(MAX_TEXT - 1).collect();
        short.push('…');
        short
    }
}

#[cfg(test)]
#[path = "outline_tests.rs"]
mod tests;
