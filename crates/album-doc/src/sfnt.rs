//! What PixAlbum needs to know about a font file (`.ttf`, `.otf`): its family, which of the four
//! styles it is, and whether it is variable. Reads only the tables it needs. The file is the
//! user's, from anywhere, so every offset and length is checked.

use std::io::{Read, Seek, SeekFrom};

/// Style keys of `FontFamily::files`.
pub(crate) const REGULAR: &str = "400";
pub(crate) const BOLD: &str = "700";
pub(crate) const ITALIC: &str = "400i";
pub(crate) const BOLD_ITALIC: &str = "700i";

/// Longest family name kept, in characters.
pub(crate) const MAX_FAMILY: usize = 100;
/// Tables a real font has at most (they have about 20).
const MAX_TABLES: u16 = 256;
/// Largest `name` table read.
const MAX_NAME_TABLE: u32 = 1 << 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FontInfo {
    pub family: String,
    pub key: &'static str,
    /// Has weights along an axis; only its default one is drawn.
    pub variable: bool,
}

/// Reads a font file, or says in plain words why it cannot be used.
pub(crate) fn read_font(file: &mut (impl Read + Seek)) -> Result<FontInfo, &'static str> {
    const BROKEN: &str = "the file is damaged or is not a font";
    let mut head = [0u8; 12];
    read_at(file, 0, &mut head).ok_or(BROKEN)?;
    match &head[..4] {
        [0, 1, 0, 0] | b"true" | b"OTTO" => {}
        b"ttcf" => return Err("it is a font collection (.ttc); add the single .ttf or .otf files"),
        b"wOFF" | b"wOF2" => return Err("it is a web font (.woff); add its .ttf or .otf file"),
        _ => return Err(BROKEN),
    }
    let count = u16_at(&head, 4).unwrap_or(0);
    if count == 0 || count > MAX_TABLES {
        return Err(BROKEN);
    }
    let mut records = vec![0u8; usize::from(count) * 16];
    read_at(file, 12, &mut records).ok_or(BROKEN)?;
    let table = |tag: &[u8; 4]| {
        records
            .as_chunks::<16>()
            .0
            .iter()
            .find(|r| &r[..4] == tag)
            .and_then(|r| Some((u32_at(r, 8)?, u32_at(r, 12)?)))
    };
    for needed in [b"cmap", b"head", b"hmtx"] {
        table(needed).ok_or(BROKEN)?;
    }

    let (at, _) = table(b"cmap").ok_or(BROKEN)?;
    let mut map = [0u8; 4];
    read_at(file, at, &mut map).ok_or(BROKEN)?;
    let mut maps = vec![0u8; usize::from(u16_at(&map, 2).unwrap_or(0).min(MAX_TABLES)) * 8];
    read_at(file, at.saturating_add(4), &mut maps).ok_or(BROKEN)?;
    let unicode = maps.as_chunks::<8>().0.iter().any(|m| {
        let (platform, encoding) = (u16_at(m, 0), u16_at(m, 2));
        platform == Some(0) || (platform == Some(3) && matches!(encoding, Some(1 | 10)))
    });
    if !unicode {
        return Err("it is an old symbol font without standard letters");
    }

    let (at, len) = table(b"name").ok_or("the font has no name inside it")?;
    if len > MAX_NAME_TABLE {
        return Err(BROKEN);
    }
    let mut names = vec![0u8; len as usize];
    read_at(file, at, &mut names).ok_or(BROKEN)?;
    let mut family = name(&names, 1)
        .or_else(|| name(&names, 16))
        .ok_or("the font has no name inside it")?;
    let style = name(&names, 2).unwrap_or_default();

    let (mut bold, mut italic) = (false, false);
    if let Some((at, len)) = table(b"OS/2")
        && len >= 64
    {
        let mut selection = [0u8; 2];
        read_at(file, at.saturating_add(62), &mut selection).ok_or(BROKEN)?;
        italic |= selection[1] & 1 != 0;
        bold |= selection[1] & 0x20 != 0;
    }
    if let Some((at, len)) = table(b"head")
        && len >= 46
    {
        let mut mac = [0u8; 2];
        read_at(file, at.saturating_add(44), &mut mac).ok_or(BROKEN)?;
        bold |= mac[1] & 1 != 0;
        italic |= mac[1] & 2 != 0;
    }
    // Some fonts set no bits but name their style, and some name a style ("Light") that is none
    // of the four: that one is a family of its own.
    let mut other = Vec::new();
    for word in style.split_whitespace() {
        match word.to_lowercase().as_str() {
            "bold" => bold = true,
            "italic" | "oblique" => italic = true,
            "regular" | "normal" | "roman" | "book" | "standard" => {}
            _ => other.push(word),
        }
    }
    let other = other.join(" ");
    if !other.is_empty() && !family.to_lowercase().ends_with(&other.to_lowercase()) {
        family = clean(&format!("{family} {other}"));
    }
    Ok(FontInfo {
        family,
        key: match (bold, italic) {
            (false, false) => REGULAR,
            (true, false) => BOLD,
            (false, true) => ITALIC,
            (true, true) => BOLD_ITALIC,
        },
        variable: table(b"fvar").is_some(),
    })
}

/// Makes DirectWrite (export) and FreeType (CanvasKit, the editor) agree on `font`, in memory:
/// where its tables contradict each other, each engine believes another one. A font it cannot
/// read stays as it is.
///
/// - Its line: without the "use typographic metrics" bit, DWrite reads the Windows ascent and
///   descent and FreeType those of `hhea`, so text would print a little higher or lower than it
///   shows. `hhea`'s are copied over the Windows ones.
/// - Its style: a bold or italic file that does not say so in its bits would be made bold or
///   slanted once more. The bits and the weight are set to the style `read_font` found.
pub fn prepare_font(font: &mut [u8]) {
    if let Ok(info) = read_font(&mut std::io::Cursor::new(&*font)) {
        let _ = level_line(font);
        let _ = mark_style(font, info.key);
    }
}

/// Table `tag`'s place in `font`, when it is at least `least` bytes long.
fn table_at(font: &[u8], tag: &[u8; 4], least: usize) -> Option<usize> {
    let count = usize::from(u16_at(font, 4)?.min(MAX_TABLES));
    let r = font
        .get(12..12 + count * 16)?
        .as_chunks::<16>()
        .0
        .iter()
        .find(|r| &r[..4] == tag)?;
    let (at, len) = (u32_at(r, 8)? as usize, u32_at(r, 12)? as usize);
    (len >= least && at.checked_add(least)? <= font.len()).then_some(at)
}

fn put(font: &mut [u8], at: usize, value: u16) -> Option<()> {
    font.get_mut(at..at + 2)?
        .copy_from_slice(&value.to_be_bytes());
    Some(())
}

fn level_line(font: &mut [u8]) -> Option<()> {
    let (hhea, os2) = (table_at(font, b"hhea", 8)?, table_at(font, b"OS/2", 78)?);
    let typographic = u16_at(font, os2 + 62)? & 0x80 != 0;
    let line = |at: usize| Some((u16_at(font, at)? as i16, u16_at(font, at + 2)? as i16));
    let (ascent, descent) = match line(hhea + 4)? {
        (0, 0) => line(os2 + 68)?,
        line => line,
    };
    if typographic || (ascent, descent) == (0, 0) {
        return None;
    }
    put(font, os2 + 74, ascent.max(0) as u16)?;
    put(font, os2 + 76, descent.min(0).unsigned_abs())
}

fn mark_style(font: &mut [u8], key: &str) -> Option<()> {
    const REGULAR_BIT: u16 = 1 << 6;
    let (bold, italic) = (key.starts_with(BOLD), key.ends_with('i'));
    if let Some(head) = table_at(font, b"head", 46) {
        let mac = u16_at(font, head + 44)? & !3;
        put(
            font,
            head + 44,
            mac | u16::from(bold) | u16::from(italic) << 1,
        )?;
    }
    let os2 = table_at(font, b"OS/2", 64)?;
    let mut selection = u16_at(font, os2 + 62)? & !(1 | 1 << 5 | REGULAR_BIT);
    selection |= u16::from(italic) | u16::from(bold) << 5;
    if !bold && !italic {
        selection |= REGULAR_BIT;
    }
    put(font, os2 + 62, selection)?;
    if bold && u16_at(font, os2 + 4)? < 600 {
        put(font, os2 + 4, 700)?;
    }
    Some(())
}

/// Name `id` of a `name` table: English for Windows first, then any Unicode one, then a Mac one.
fn name(table: &[u8], id: u16) -> Option<String> {
    let count = usize::from(u16_at(table, 2)?);
    let strings = usize::from(u16_at(table, 4)?);
    let mut best: Option<(u8, String)> = None;
    for i in 0..count {
        let r = table.get(6 + i * 12..18 + i * 12)?;
        if u16_at(r, 6)? != id {
            continue;
        }
        let (platform, language) = (u16_at(r, 0)?, u16_at(r, 4)?);
        let rank = match (platform, language) {
            (3, 0x0409) => 0,
            (0, _) => 1,
            (3, _) => 2,
            (1, 0) => 3,
            _ => continue,
        };
        if best.as_ref().is_some_and(|(b, _)| *b <= rank) {
            continue;
        }
        let start = strings + usize::from(u16_at(r, 10)?);
        let Some(bytes) = table.get(start..start + usize::from(u16_at(r, 8)?)) else {
            continue;
        };
        let text = if platform == 1 {
            bytes
                .iter()
                .filter(|b| b.is_ascii())
                .map(|&b| char::from(b))
                .collect()
        } else {
            let units: Vec<u16> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&units)
        };
        let text = clean(&text);
        if !text.is_empty() {
            best = Some((rank, text));
        }
    }
    best.map(|(_, text)| text)
}

/// A name fit for lists, CSS and Claude's quoted words: no quotes, backslashes or control
/// characters, single spaces, at most `MAX_FAMILY` characters.
fn clean(text: &str) -> String {
    let kept: String = text
        .chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .filter(|&c| usable(c))
        .collect();
    let joined = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    let short: String = joined.chars().take(MAX_FAMILY).collect();
    short.trim_end().to_owned()
}

pub(crate) fn usable(c: char) -> bool {
    !c.is_control() && !matches!(c, '"' | '\\' | '\u{201C}' | '\u{201D}' | '\u{FFFD}')
}

fn read_at(file: &mut (impl Read + Seek), at: u32, into: &mut [u8]) -> Option<()> {
    file.seek(SeekFrom::Start(u64::from(at))).ok()?;
    file.read_exact(into).ok()
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_be_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

#[cfg(test)]
#[path = "sfnt_tests.rs"]
pub(crate) mod tests;
