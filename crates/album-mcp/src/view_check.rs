//! `view mode=check`: which spreads deserve a look, and why, in a line each. No image: Claude
//! then looks only at these.

use album_catalog::Catalog;
use album_doc::Album;
use album_library::{SpreadNote, check_album};

use crate::albums::range_text;
use crate::text::photo_id;

/// Spreads listed; the rest are named as a range.
const ROWS: usize = 30;
/// Notes on one spread; the rest are counted.
const NOTES: usize = 4;

/// The listing for `numbers` (from 1; empty: every spread).
pub(crate) fn check(album: &Album, catalog: &Catalog, numbers: &[u32]) -> Result<String, String> {
    let found = check_album(catalog, album).map_err(|e| e.to_string())?;
    let asked = |at: usize| numbers.is_empty() || numbers.contains(&(at as u32 + 1));
    let mut look: Vec<u32> = Vec::new();
    let mut rows = Vec::new();
    for (&at, notes) in found.spreads.iter().filter(|(at, _)| asked(**at)) {
        look.push(at as u32 + 1);
        let mut words: Vec<String> = notes.iter().take(NOTES).map(note).collect();
        if notes.len() > NOTES {
            words.push(format!("{} more", notes.len() - NOTES));
        }
        rows.push(format!("s{} {}", at + 1, words.join(" · ")));
    }
    let overlaps: Vec<u32> = found
        .overlaps
        .iter()
        .filter(|&&at| asked(at))
        .map(|&at| at as u32 + 1)
        .collect();
    let mut out = format!("check {} · {} spreads", album.name, album.spreads.len());
    if rows.is_empty() && overlaps.is_empty() {
        out.push_str(" · nothing stands out");
        return Ok(out);
    }
    for row in rows.iter().take(ROWS) {
        out.push('\n');
        out.push_str(row);
    }
    if rows.len() > ROWS {
        out.push_str(&format!("\nalso {}", range_text(&look[ROWS..])));
    }
    if !overlaps.is_empty() {
        out.push_str(&format!(
            "\nsharp photos lie on sharp ones: {}",
            range_text(&overlaps)
        ));
        look.extend(overlaps);
        look.sort_unstable();
        look.dedup();
    }
    out.push_str(&format!(
        "\nLook: view mode=sheet spreads={}",
        range_text(&look)
    ));
    Ok(out)
}

fn note(n: &SpreadNote) -> String {
    match n {
        SpreadNote::Fold { photo } => format!("{} over the fold", photo_id((*photo).into())),
        SpreadNote::Crop { photo, shown } => {
            format!("{} shows {:.0} %", photo_id((*photo).into()), 100.0 * shown)
        }
        SpreadNote::Again { photo, on } => {
            format!("{} is also on s{}", photo_id((*photo).into()), on + 1)
        }
        SpreadNote::Burst { photo, other, on } => format!(
            "{} is one burst with {} on s{}",
            photo_id((*photo).into()),
            photo_id((*other).into()),
            on + 1
        ),
        SpreadNote::SameLayout { on } => format!("same layout as s{}", on + 1),
    }
}
