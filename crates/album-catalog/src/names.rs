//! "Select from a list of file names": the names a client picked, pasted from an email or a
//! gallery export, matched to photos. Any separator works (lines, commas, spaces, " OR "),
//! folders and extensions are ignored, and a number alone (0401) matches names ending in it.

use std::collections::{HashMap, HashSet};

use rusqlite::{Connection, params};
use serde::Serialize;
use specta::Type;

use crate::error::{CatalogError, Result};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NameMatch {
    /// The photos found, in the order the names were given.
    pub ids: Vec<u32>,
    /// Distinct names given, and how many of them matched a photo.
    pub asked: u32,
    pub found: u32,
    /// Names no photo has, as written.
    pub not_found: Vec<String>,
    /// Names more than one photo has (two cameras both wrote IMG_0401), as written.
    pub repeated: Vec<String>,
}

/// Separators between names. Spaces are tried after a whole piece fails, so a name with a space
/// in it still works.
fn pieces(text: &str) -> impl Iterator<Item = &str> {
    text.split(['\n', '\r', ',', ';', '\t', '|'])
        .map(clean)
        .filter(|s| !s.is_empty())
}

fn clean(s: &str) -> &str {
    s.trim()
        .trim_matches(['"', '\'', '`', '(', ')', '[', ']'])
        .trim()
}

/// "D:\Shoot\IMG_0401.JPG" → "img_0401". An extension is 2–5 letters or digits after the last dot.
fn stem(name: &str) -> String {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let base = match file.rsplit_once('.') {
        Some((base, ext))
            if !base.is_empty()
                && (2..=5).contains(&ext.len())
                && ext.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            base
        }
        _ => file,
    };
    base.to_lowercase()
}

/// The digits a stem ends with, after a non-digit: "img_0401" → "0401".
fn trailing_number(stem: &str) -> Option<&str> {
    let start = stem
        .rfind(|c: char| !c.is_ascii_digit())
        .map_or(0, |i| i + 1);
    (start > 0 && start < stem.len()).then(|| &stem[start..])
}

struct Photos {
    by_stem: HashMap<String, Vec<u32>>,
    by_number: HashMap<String, Vec<u32>>,
}

impl Photos {
    fn load(conn: &Connection) -> Result<Self> {
        let mut by_stem: HashMap<String, Vec<u32>> = HashMap::new();
        let mut by_number: HashMap<String, Vec<u32>> = HashMap::new();
        let mut stmt = conn.prepare("SELECT id, name FROM photos ORDER BY id")?;
        let mut rows = stmt.query([])?;
        while let Some(r) = rows.next()? {
            let id: i64 = r.get(0)?;
            let id = u32::try_from(id).map_err(|_| CatalogError::IdRange(id))?;
            let s = stem(&r.get::<_, String>(1)?);
            if let Some(n) = trailing_number(&s) {
                by_number.entry(n.to_string()).or_default().push(id);
            }
            by_stem.entry(s).or_default().push(id);
        }
        Ok(Self { by_stem, by_number })
    }

    fn find(&self, name: &str) -> Option<&[u32]> {
        let s = stem(name);
        if let Some(ids) = self.by_stem.get(&s) {
            return Some(ids);
        }
        let numeric = s.len() >= 3 && s.chars().all(|c| c.is_ascii_digit());
        numeric
            .then(|| self.by_number.get(&s))
            .flatten()
            .map(Vec::as_slice)
    }
}

/// Matches pasted names to the project's photos.
pub fn match_names(conn: &Connection, text: &str) -> Result<NameMatch> {
    let photos = Photos::load(conn)?;
    let mut out = NameMatch::default();
    let mut seen_names = HashSet::new();
    let mut seen_ids = HashSet::new();
    let mut add = |name: &str, ids: Option<&[u32]>, out: &mut NameMatch| {
        if !seen_names.insert(stem(name)) {
            return;
        }
        out.asked += 1;
        match ids {
            None => out.not_found.push(name.to_string()),
            Some(ids) => {
                out.found += 1;
                if ids.len() > 1 {
                    out.repeated.push(name.to_string());
                }
                out.ids
                    .extend(ids.iter().filter(|id| seen_ids.insert(**id)));
            }
        }
    };
    for piece in pieces(text) {
        if let Some(ids) = photos.find(piece) {
            add(piece, Some(ids), &mut out);
            continue;
        }
        let words: Vec<&str> = piece
            .split_whitespace()
            .map(clean)
            .filter(|w| {
                !w.is_empty() && !w.eq_ignore_ascii_case("or") && !w.eq_ignore_ascii_case("and")
            })
            .collect();
        for word in words {
            add(word, photos.find(word), &mut out);
        }
    }
    Ok(out)
}

/// Adds a keyword to photos. Returns how many did not have it yet.
pub fn add_keyword(conn: &mut Connection, ids: &[i64], keyword: &str) -> Result<u32> {
    let keyword = keyword.trim();
    if keyword.is_empty() || keyword.chars().count() > 100 {
        return Err(CatalogError::Invalid(
            "A keyword needs 1 to 100 characters.".into(),
        ));
    }
    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO keywords (name) VALUES (?1) ON CONFLICT (name) DO NOTHING",
        [keyword],
    )?;
    let keyword_id: i64 =
        tx.query_row("SELECT id FROM keywords WHERE name = ?1", [keyword], |r| {
            r.get(0)
        })?;
    let mut added = 0;
    {
        let mut stmt = tx.prepare(
            "INSERT INTO photo_keywords (photo_id, keyword_id) \
             SELECT id, ?2 FROM photos WHERE id = ?1 ON CONFLICT DO NOTHING",
        )?;
        for id in ids {
            added += stmt.execute(params![id, keyword_id])? as u32;
        }
    }
    tx.commit()?;
    Ok(added)
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
