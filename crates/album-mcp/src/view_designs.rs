//! `view mode=designs`: the album designs one spread could take, those not used in the album yet
//! and the best first, with the ideas they show (`rise`, `quilt`…) to choose by.
//! `mode="designs rise"` keeps one idea, `"designs words"` also lists those with places for words, which are otherwise left out: words are the user's call.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use album_catalog::Catalog;
use album_doc::Album;
use album_library::{album_designs, design};

/// Rows listed: enough to choose from, few enough to stay short.
const ROWS: usize = 8;
/// Ideas named after the rows.
const IDEAS: usize = 12;
/// The word that also lists designs with places for words.
const WORDS: &str = "words";

/// The listing for spread `number` (from 1); `wanted` is what follows `designs` in the mode.
pub(crate) fn designs(
    album: &Album,
    catalog: &Catalog,
    number: u32,
    wanted: &str,
) -> Result<String, String> {
    let spread = &album.spreads[number as usize - 1];
    let wanted = wanted.to_ascii_lowercase();
    let (words, ideas): (Vec<&str>, Vec<&str>) = wanted
        .split([' ', ','])
        .filter(|w| !w.is_empty())
        .partition(|w| *w == WORDS);
    let found = album_designs(catalog, album, spread.id, None).map_err(|e| e.to_string())?;
    // Closest count first: only those as near as the nearest that is not empty-handed.
    let photos = found
        .first()
        .map_or(0, |s| s.frames.iter().filter(|f| f.photo.is_some()).count());
    if photos == 0 {
        return Err(format!(
            "s{number} has no photos to choose a design by: photos s{number} p… first \
             (designs are for two-page spreads)."
        ));
    }
    let used: BTreeMap<&str, usize> = album
        .spreads
        .iter()
        .enumerate()
        .rev()
        .filter(|(i, _)| *i + 1 != number as usize)
        .filter_map(|(i, s)| Some((s.template.as_deref()?, i + 1)))
        .collect();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut rows = Vec::new();
    for s in &found {
        let Some(d) = design(&s.id) else { continue };
        if s.frames.len() != photos || (d.has_words() && words.is_empty()) {
            continue;
        }
        for p in &d.patterns {
            *counts.entry(p).or_default() += 1;
        }
        if !ideas.iter().all(|w| d.patterns.iter().any(|p| p == w)) {
            continue;
        }
        let mut row = format!("{} {:.0} {}", s.id, s.score, d.patterns.join(","));
        if d.fold {
            row.push_str(" · photo over the fold");
        }
        if d.has_words() {
            row.push_str(" · words");
        }
        if let Some(on) = used.get(s.id.as_str()) {
            row.push_str(&format!(" · used s{on}"));
        }
        rows.push((used.contains_key(s.id.as_str()), row));
    }
    // Stable: the best first, those the album has not used yet before the others.
    rows.sort_by_key(|(used, _)| *used);
    let now = spread.template.as_deref().unwrap_or("free");
    let mut out = format!(
        "s{number} · {photos} photos · now {now} · {} designs",
        rows.len()
    );
    if rows.len() > ROWS {
        out.push_str(&format!(", best {ROWS}"));
    }
    out.push('\n');
    for (_, row) in rows.iter().take(ROWS) {
        out.push_str(row);
        out.push('\n');
    }
    let mut counts: Vec<(&str, usize)> = counts.into_iter().collect();
    counts.sort_by_key(|&(name, n)| (Reverse(n), name));
    let ideas: Vec<String> = counts
        .iter()
        .take(IDEAS)
        .map(|(name, n)| format!("{name} {n}"))
        .collect();
    if !ideas.is_empty() {
        out.push_str(&format!(
            "Ideas for {photos} photos: {}\n",
            ideas.join(", ")
        ));
    }
    out.push_str(&format!("Apply: edit ops=[\"layout s{number} <id>\"]"));
    Ok(out)
}
