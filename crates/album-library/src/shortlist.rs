//! A shortlist of the shoot for Claude Code to look at: the photo checks thin it first, so that
//! only photos worth a look are drawn on sheets. `shortlist:250` in a filter becomes their ids.

use std::collections::HashSet;

use album_catalog::{Catalog, build_photos, list_photos};
use album_layout::{BuildPhoto, Chapters, share_spreads, thin_bursts, worth};

use crate::auto_build::build_photo;
use crate::error::{LibraryError, Result};

/// The word a filter asks for it with.
const WORD: &str = "shortlist:";
/// The most photos a shortlist holds.
pub const MAX_SHORTLIST: usize = 1000;

/// About `size` photos of the shoot to choose from, by time: every pick and starred photo, then
/// the best of the rest, spread evenly over each part of the day. Rejects, missing files and
/// extra burst shots are left out; so are faulty photos, unless a part of the day has no others.
pub fn shortlist(catalog: &Catalog, size: usize) -> Result<Vec<u32>> {
    let conn = catalog.conn();
    let photos: Vec<BuildPhoto> = build_photos(conn, "not missing and not flag:reject")?
        .into_iter()
        .map(build_photo)
        .collect();
    let faulty: HashSet<u32> = list_photos(conn, "issue", album_catalog::PhotoSort::Time, false)?
        .ids
        .into_iter()
        .collect();
    let all: Vec<usize> = (0..photos.len()).collect();
    let (usable, _) = thin_bursts(&photos, &all);
    // By time, untimed ones last, as the catalog lists them.
    let (mut chosen, rest): (Vec<usize>, Vec<usize>) = usable
        .into_iter()
        .partition(|&i| photos[i].info.pick || photos[i].info.rating > 0);
    let room = size.saturating_sub(chosen.len()).min(rest.len());
    if room > 0 {
        let times: Vec<Option<i64>> = rest.iter().map(|&i| photos[i].taken_ms).collect();
        let mut chapters = Chapters::split(&times);
        chapters.at_most(room);
        let parts: Vec<Vec<usize>> = chapters
            .ranges
            .into_iter()
            .map(|r| {
                let part = &rest[r];
                let clean = |i: &usize| !faulty.contains(&photos[*i].photo.id);
                match part.iter().any(clean) {
                    true => part.iter().copied().filter(clean).collect(),
                    false => part.to_vec(),
                }
            })
            .collect();
        let sizes: Vec<usize> = parts.iter().map(Vec::len).collect();
        let room = room.min(sizes.iter().sum());
        for (part, share) in parts.iter().zip(share_spreads(&sizes, room)) {
            chosen.extend(runs(part, share).filter_map(|run| {
                let best = run
                    .iter()
                    .enumerate()
                    .max_by_key(|&(at, &i)| (worth(&photos[i].info), std::cmp::Reverse(at)));
                best.map(|(_, &i)| i)
            }));
        }
        chosen.sort_unstable();
    }
    Ok(chosen.into_iter().map(|i| photos[i].photo.id).collect())
}

/// `part` cut into `share` runs of nearly the same length.
fn runs(part: &[usize], share: usize) -> impl Iterator<Item = &[usize]> {
    let n = part.len();
    (0..share).map(move |k| &part[k * n / share..(k + 1) * n / share])
}

/// `filter` with each `shortlist:N` in it replaced by the ids of that shortlist, so that it can
/// be combined with other conditions: `shortlist:250 and date:2026-12-20`.
pub fn expand_shortlist(catalog: &Catalog, filter: &str) -> Result<String> {
    let mut out = String::with_capacity(filter.len());
    let mut rest = filter;
    while let Some((before, size, after)) = next(rest)? {
        out.push_str(before);
        let ids = shortlist(catalog, size)?;
        if ids.is_empty() {
            return Err(LibraryError::Invalid(
                "No photos to shortlist: import some first, or all are rejected.".into(),
            ));
        }
        let ids: Vec<String> = ids.iter().map(u32::to_string).collect();
        out.push_str("id:");
        out.push_str(&ids.join(","));
        rest = after;
    }
    out.push_str(rest);
    Ok(out)
}

/// The next `shortlist:N` in `text`: what is before it, N, and what follows.
fn next(text: &str) -> Result<Option<(&str, usize, &str)>> {
    // ASCII lower case keeps every byte in its place.
    let lower = text.to_ascii_lowercase();
    let starts = |at: usize| {
        text[..at]
            .chars()
            .next_back()
            .is_none_or(|c| c.is_whitespace() || c == '(')
    };
    let Some((at, _)) = lower.match_indices(WORD).find(|&(at, _)| starts(at)) else {
        return Ok(None);
    };
    let after = &text[at + WORD.len()..];
    let end = after
        .find(|c: char| c.is_whitespace() || c == ')')
        .unwrap_or(after.len());
    let size = after[..end]
        .parse()
        .ok()
        .filter(|n| (1..=MAX_SHORTLIST).contains(n))
        .ok_or_else(|| {
            LibraryError::Invalid(format!(
                "shortlist needs a number from 1 to {MAX_SHORTLIST}, like shortlist:250."
            ))
        })?;
    Ok(Some((&text[..at], size, &after[end..])))
}

#[cfg(test)]
#[path = "shortlist_tests.rs"]
mod tests;
