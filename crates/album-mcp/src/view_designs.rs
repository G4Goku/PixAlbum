//! `view mode=designs`: the album designs a spread could take, those not used in the album yet
//! and the best first, with the ideas they show (`rise`, `quilt`…) to choose by; for several
//! spreads at once, a few each. `mode="designs rise"` keeps one idea, `"designs words"` also
//! lists those with places for words, which are otherwise left out: words are the user's call.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use album_catalog::Catalog;
use album_doc::Album;
use album_library::{album_designs, design};

/// Rows listed for one spread, and for each of several: enough to choose from, and short.
const ROWS: usize = 8;
const ROWS_EACH: usize = 3;
/// Spreads one call answers for.
const SPREADS: usize = 12;
/// Ideas named after one spread's rows.
const IDEAS: usize = 12;
/// The word that also lists designs with places for words.
const WORDS: &str = "words";

/// What to list: designs that show every one of `ideas`.
struct Wanted<'a> {
    ideas: Vec<&'a str>,
    words: bool,
    rows: usize,
}

/// The listing for spreads `numbers` (from 1); `wanted` is what follows `designs` in the mode.
pub(crate) fn designs(
    album: &Album,
    catalog: &Catalog,
    numbers: &[u32],
    wanted: &str,
) -> Result<String, String> {
    if numbers.is_empty() || numbers.len() > SPREADS {
        return Err(format!(
            "mode=designs needs spreads, at most {SPREADS}: spreads=3 or 3,7,9."
        ));
    }
    let text = wanted.to_ascii_lowercase();
    let (words, ideas): (Vec<&str>, Vec<&str>) = text
        .split([' ', ','])
        .filter(|w| !w.is_empty())
        .partition(|w| *w == WORDS);
    let one = numbers.len() == 1;
    let wanted = Wanted {
        ideas,
        words: !words.is_empty(),
        rows: if one { ROWS } else { ROWS_EACH },
    };
    // What one spread is offered is offered to the next ones last.
    let mut offered = BTreeSet::new();
    let mut out = String::new();
    for &number in numbers {
        out.push_str(&listing(album, catalog, number, &wanted, &mut offered)?);
    }
    let sample = numbers[0];
    out.push_str(&format!("Apply: edit ops=[\"layout s{sample} <id>\"]"));
    Ok(out)
}

/// One spread's designs, a line each.
fn listing(
    album: &Album,
    catalog: &Catalog,
    number: u32,
    wanted: &Wanted,
    offered: &mut BTreeSet<String>,
) -> Result<String, String> {
    let spread = &album.spreads[number as usize - 1];
    let found = album_designs(catalog, album, spread.id, None).map_err(|e| e.to_string())?;
    let photos = found
        .first()
        .map_or(0, |s| s.frames.iter().filter(|f| f.photo.is_some()).count());
    if photos == 0 {
        return Ok(format!(
            "s{number} · no photos to choose by: photos s{number} p… first (two-page spreads only)\n"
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
        if s.frames.len() != photos || (d.has_words() && !wanted.words) {
            continue;
        }
        for p in &d.patterns {
            *counts.entry(p).or_default() += 1;
        }
        if !wanted
            .ideas
            .iter()
            .all(|w| d.patterns.iter().any(|p| p == w))
        {
            continue;
        }
        let mut row = format!("{} {:.0} {}", s.id, s.score, d.patterns.join(","));
        if d.fold {
            row.push_str(" · photo over the fold");
        }
        if d.has_words() {
            row.push_str(" · words");
        }
        let on = used.get(s.id.as_str());
        if let Some(on) = on {
            row.push_str(&format!(" · used s{on}"));
        }
        rows.push((on.is_some(), offered.contains(&s.id), &s.id, row));
    }
    // Stable: the best first, those already used or offered after the others.
    rows.sort_by_key(|(used, offered, ..)| (*used, *offered));
    let now = spread.template.as_deref().unwrap_or("free");
    let mut out = format!(
        "s{number} · {photos} photos · now {now} · {} designs",
        rows.len()
    );
    if rows.len() > wanted.rows {
        out.push_str(&format!(", best {}", wanted.rows));
    }
    out.push('\n');
    for (_, _, id, row) in rows.iter().take(wanted.rows) {
        offered.insert((*id).clone());
        out.push_str(row);
        out.push('\n');
    }
    if wanted.rows == ROWS && !counts.is_empty() {
        let mut counts: Vec<(&str, usize)> = counts.into_iter().collect();
        counts.sort_by_key(|&(name, n)| (Reverse(n), name));
        let ideas: Vec<String> = counts
            .iter()
            .take(IDEAS)
            .map(|(name, n)| format!("{name} {n}"))
            .collect();
        out.push_str(&format!(
            "Ideas for {photos} photos: {}\n",
            ideas.join(", ")
        ));
    }
    Ok(out)
}
