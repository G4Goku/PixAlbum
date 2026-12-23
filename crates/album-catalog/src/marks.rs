//! Ratings, flags and colour labels: reading and writing them, and saying what a change did.

use std::path::PathBuf;

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::{CatalogError, Result};
use crate::query::LABELS;

/// A photo's marks.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Marks {
    /// 0–5.
    pub rating: u8,
    /// -1 reject, 0 none, 1 pick.
    pub flag: i8,
    /// red | yellow | green | blue | purple
    pub label: Option<String>,
}

/// A change to the marks of some photos. Fields left out stay as they are.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MarkSet {
    /// 0–5 stars; 0 clears the rating.
    pub rating: Option<u8>,
    /// 1 pick, -1 reject, 0 unflag.
    pub flag: Option<i8>,
    /// red, yellow, green, blue or purple; "none" clears the label.
    pub label: Option<String>,
}

impl MarkSet {
    /// Refuses values the catalog cannot hold, and an empty change.
    pub fn check(&self) -> Result<()> {
        let bad = |m: &str| Err(CatalogError::InvalidMark(m.into()));
        if self.rating.is_none() && self.flag.is_none() && self.label.is_none() {
            return bad("Say what to change: a rating, a flag or a label.");
        }
        if self.rating.is_some_and(|r| r > 5) {
            return bad("A rating is 0 to 5 stars.");
        }
        if self.flag.is_some_and(|f| !(-1..=1).contains(&f)) {
            return bad("A flag is 1 (pick), -1 (reject) or 0 (none).");
        }
        if let Some(label) = &self.label {
            let label = label.to_ascii_lowercase();
            if label != "none" && !LABELS.contains(&label.as_str()) {
                return bad("A label is red, yellow, green, blue, purple or none.");
            }
        }
        Ok(())
    }

    /// `marks` with this change made. Call [`MarkSet::check`] first.
    pub fn apply(&self, marks: &Marks) -> Marks {
        let label = match self.label.as_deref().map(str::to_ascii_lowercase) {
            None => marks.label.clone(),
            Some(l) if l == "none" => None,
            Some(l) => Some(l),
        };
        Marks {
            rating: self.rating.unwrap_or(marks.rating),
            flag: self.flag.unwrap_or(marks.flag),
            label,
        }
    }

    /// What the change does to `count` photos, for the undo list: "Rated 3 photos 4 stars".
    pub fn describe(&self, count: usize) -> String {
        let photos = if count == 1 {
            "1 photo".to_string()
        } else {
            format!("{count} photos")
        };
        match (self.rating, self.flag, self.label.as_deref()) {
            (Some(0), None, None) => format!("Cleared the rating of {photos}"),
            (Some(1), None, None) => format!("Rated {photos} 1 star"),
            (Some(n), None, None) => format!("Rated {photos} {n} stars"),
            (None, Some(1), None) => format!("Picked {photos}"),
            (None, Some(-1), None) => format!("Rejected {photos}"),
            (None, Some(_), None) => format!("Unflagged {photos}"),
            (None, None, Some(l)) if l.eq_ignore_ascii_case("none") => {
                format!("Cleared the label of {photos}")
            }
            (None, None, Some(l)) => format!("Labelled {photos} {}", l.to_ascii_lowercase()),
            _ => format!("Marked {photos}: {}", self.parts().join(", ")),
        }
    }

    /// Each change on its own: "4 stars", "picked", "red".
    fn parts(&self) -> Vec<String> {
        let rating = self.rating.map(|r| match r {
            0 => "no rating".to_string(),
            1 => "1 star".to_string(),
            n => format!("{n} stars"),
        });
        let flag = self.flag.map(|f| {
            match f {
                1 => "picked",
                -1 => "rejected",
                _ => "unflagged",
            }
            .to_string()
        });
        let label = self.label.as_deref().map(|l| {
            if l.eq_ignore_ascii_case("none") {
                "no label".to_string()
            } else {
                l.to_ascii_lowercase()
            }
        });
        [rating, flag, label].into_iter().flatten().collect()
    }
}

/// The marks of the photos in `ids` that exist, in the order asked.
pub fn read_marks(conn: &Connection, ids: &[i64]) -> Result<Vec<(i64, Marks)>> {
    let mut stmt = conn.prepare_cached("SELECT rating, flag, label FROM photos WHERE id = ?")?;
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let marks = stmt
            .query_row([id], |r| {
                Ok(Marks {
                    rating: r.get(0)?,
                    flag: r.get(1)?,
                    label: r.get(2)?,
                })
            })
            .optional()?;
        if let Some(marks) = marks {
            out.push((id, marks));
        }
    }
    Ok(out)
}

/// Sets the marks of each photo. Run it inside a write transaction.
pub fn write_marks<'a>(
    conn: &Connection,
    changes: impl IntoIterator<Item = (i64, &'a Marks)>,
) -> Result<()> {
    let mut stmt =
        conn.prepare_cached("UPDATE photos SET rating = ?, flag = ?, label = ? WHERE id = ?")?;
    for (id, m) in changes {
        stmt.execute(params![m.rating, m.flag, m.label, id])?;
    }
    Ok(())
}

/// Where each photo's original is: its folder joined with its file name.
pub fn photo_paths(conn: &Connection, ids: &[i64]) -> Result<Vec<(i64, PathBuf)>> {
    let mut stmt = conn.prepare_cached(
        "SELECT f.path, p.name FROM photos p JOIN folders f ON f.id = p.folder_id WHERE p.id = ?",
    )?;
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let row: Option<(String, String)> = stmt
            .query_row([id], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?;
        if let Some((folder, name)) = row {
            out.push((id, PathBuf::from(folder).join(name)));
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "marks_tests.rs"]
mod tests;
