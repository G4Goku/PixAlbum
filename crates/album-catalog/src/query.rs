//! Reading photos for the Library view: a filtered, sorted list in columns, and one photo's
//! details.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params_from_iter};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::civil::format_ms;
use crate::error::{CatalogError, Result};
use crate::filter;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum PhotoSort {
    /// Capture time; photos without one go last.
    #[default]
    Time,
    Name,
    Rating,
    /// Import order.
    Imported,
    /// The keep score of the photo checks; photos not checked yet go last either way.
    Score,
}

/// The photos of one list, as parallel columns: index `i` of every vector is one photo. Columns
/// keep 10,000 photos to a small message.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PhotoColumns {
    pub ids: Vec<u32>,
    /// Upright width ÷ height × 1000; 1500 when the size is unknown.
    pub aspect: Vec<u16>,
    pub rating: Vec<u8>,
    /// -1 reject, 0 none, 1 pick.
    pub flag: Vec<i8>,
    /// 0 none, 1 red, 2 yellow, 3 green, 4 blue, 5 purple.
    pub label: Vec<u8>,
    /// Preview state: 0 none, 1 embedded thumbnail, 2 thumbnail, 3 preview.
    pub state: Vec<u8>,
    /// Ids of the listed photos whose files cannot be found (usually none, so not a column).
    pub missing: Vec<u32>,
    /// Keep score 0–100 from the photo checks; 255 while not checked yet.
    pub score: Vec<u8>,
    /// Check issue bits: soft 1, dark 2, bright 4, noisy 8, dup 16 (an extra shot of a burst).
    pub issues: Vec<u8>,
    /// The id of the best photo of its burst (itself for the best one); 0 when alone.
    pub group: Vec<u32>,
}

/// `PhotoColumns.score` of a photo not checked yet.
pub const NOT_CHECKED: u8 = 255;

pub const LABELS: [&str; 5] = ["red", "yellow", "green", "blue", "purple"];

/// The `PhotoColumns.label` code of a label: 0 none, 1 red … 5 purple.
pub fn label_code(label: Option<&str>) -> u8 {
    label
        .and_then(|l| LABELS.iter().position(|x| *x == l))
        .map_or(0, |i| i as u8 + 1)
}

/// EXIF orientations 5–8 turn the picture a quarter, so width and height swap.
pub(crate) fn upright(width: u32, height: u32, orientation: u8) -> (u32, u32) {
    if (5..=8).contains(&orientation) {
        (height, width)
    } else {
        (width, height)
    }
}

fn aspect(width: u32, height: u32, orientation: u8) -> u16 {
    let (w, h) = upright(width, height, orientation);
    if w == 0 || h == 0 {
        return 1500;
    }
    (u64::from(w) * 1000 / u64::from(h)).clamp(100, 10_000) as u16
}

pub(crate) fn order_by(sort: PhotoSort, descending: bool) -> String {
    let dir = if descending { "DESC" } else { "ASC" };
    match sort {
        PhotoSort::Time => {
            format!("p.taken_ms IS NULL, p.taken_ms {dir}, p.name COLLATE NOCASE {dir}, p.id {dir}")
        }
        PhotoSort::Name => format!("p.name COLLATE NOCASE {dir}, p.id {dir}"),
        PhotoSort::Rating => format!("p.rating {dir}, p.taken_ms, p.id"),
        PhotoSort::Imported => format!("p.id {dir}"),
        PhotoSort::Score => format!(
            "(SELECT a.score FROM analysis a WHERE a.photo_id = p.id) IS NULL, \
             (SELECT a.score FROM analysis a WHERE a.photo_id = p.id) {dir}, p.taken_ms, p.id"
        ),
    }
}

/// The photos matching `filter` (see [`filter::parse`]), in order.
pub fn list_photos(
    conn: &Connection,
    filter: &str,
    sort: PhotoSort,
    descending: bool,
) -> Result<PhotoColumns> {
    let f = filter::parse(filter)?;
    let sql = format!(
        "SELECT p.id, p.width, p.height, p.orientation, p.rating, p.flag, p.label, p.preview_state, \
                p.missing, a.score, a.issues, a.grp \
         FROM photos p LEFT JOIN analysis a ON a.photo_id = p.id WHERE {} ORDER BY {}",
        f.sql,
        order_by(sort, descending)
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut rows = stmt.query(params_from_iter(f.params))?;
    let mut out = PhotoColumns::default();
    while let Some(r) = rows.next()? {
        let id: i64 = r.get(0)?;
        let id = u32::try_from(id).map_err(|_| CatalogError::IdRange(id))?;
        out.ids.push(id);
        out.aspect.push(aspect(r.get(1)?, r.get(2)?, r.get(3)?));
        out.rating.push(r.get(4)?);
        out.flag.push(r.get(5)?);
        out.label
            .push(label_code(r.get::<_, Option<String>>(6)?.as_deref()));
        out.state.push(r.get(7)?);
        if r.get::<_, bool>(8)? {
            out.missing.push(id);
        }
        out.score
            .push(r.get::<_, Option<u8>>(9)?.unwrap_or(NOT_CHECKED));
        out.issues.push(r.get::<_, Option<u8>>(10)?.unwrap_or(0));
        let group = r.get::<_, Option<i64>>(11)?.unwrap_or(0);
        out.group.push(u32::try_from(group).unwrap_or(0));
    }
    Ok(out)
}

/// What the loupe's info panel shows about one photo.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PhotoInfo {
    pub id: u32,
    pub name: String,
    pub folder: String,
    /// Upright size in pixels; 0 when unknown.
    pub width: u32,
    pub height: u32,
    /// Capture time after camera sync, "YYYY-MM-DD HH:MM:SS".
    pub taken: Option<String>,
    pub camera: Option<String>,
    pub lens: Option<String>,
    pub iso: Option<u32>,
    pub shutter: Option<String>,
    pub aperture: Option<f64>,
    pub focal: Option<f64>,
    pub rating: u8,
    pub flag: i8,
    pub label: Option<String>,
    pub keywords: Vec<String>,
    pub missing: bool,
    /// Keep score 0–100 from the photo checks; None while not checked yet.
    pub score: Option<u8>,
    /// Check issue bits (see `ISSUES`).
    pub issues: u8,
    /// For an extra shot of a burst: the file name of the burst's best photo.
    pub best: Option<String>,
}

/// The fingerprints of the photos in `ids` that are in the catalog.
pub fn fingerprints(conn: &Connection, ids: &[u32]) -> Result<HashMap<u32, String>> {
    let mut stmt = conn.prepare_cached("SELECT fp FROM photos WHERE id = ?")?;
    let mut found = HashMap::new();
    for &id in ids {
        if let Some(fp) = stmt.query_row([id], |r| r.get::<_, String>(0)).optional()? {
            found.insert(id, fp);
        }
    }
    Ok(found)
}

/// What choosing a layout needs to know about a photo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LayoutPhoto {
    /// Upright size in pixels; 0 when unknown.
    pub width: u32,
    pub height: u32,
    pub rating: u8,
    pub pick: bool,
}

/// The photos among `ids` that the catalog has.
pub fn layout_photos(conn: &Connection, ids: &[u32]) -> Result<HashMap<u32, LayoutPhoto>> {
    let mut stmt = conn.prepare_cached(
        "SELECT width, height, orientation, rating, flag FROM photos WHERE id = ?",
    )?;
    let mut found = HashMap::new();
    for &id in ids {
        let row = stmt
            .query_row([id], |r| {
                let (width, height) = upright(r.get(0)?, r.get(1)?, r.get(2)?);
                Ok(LayoutPhoto {
                    width,
                    height,
                    rating: r.get(3)?,
                    pick: r.get::<_, i8>(4)? == 1,
                })
            })
            .optional()?;
        if let Some(p) = row {
            found.insert(id, p);
        }
    }
    Ok(found)
}

/// What Auto Build needs to know about a photo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuildRow {
    pub id: u32,
    pub fp: String,
    /// Upright size in pixels; 0 when unknown.
    pub width: u32,
    pub height: u32,
    pub rating: u8,
    pub pick: bool,
    /// Capture time after camera sync.
    pub taken_ms: Option<i64>,
    /// The photo checks' keep score; None until checked.
    pub keep: Option<u8>,
    /// Its burst: the id of the burst's best photo; None outside a burst.
    pub burst: Option<u32>,
}

/// The photos that pass `filter` (the filter language), by time, untimed ones last.
pub fn build_photos(conn: &Connection, filter: &str) -> Result<Vec<BuildRow>> {
    let f = filter::parse(filter)?;
    let sql = format!(
        "SELECT p.id, p.fp, p.width, p.height, p.orientation, p.rating, p.flag, p.taken_ms, \
         a.score, a.grp FROM photos p LEFT JOIN analysis a ON a.photo_id = p.id \
         WHERE {} ORDER BY {}",
        f.sql,
        order_by(PhotoSort::Time, false)
    );
    let mut stmt = conn.prepare(&sql)?;
    let mut rows = stmt.query(params_from_iter(f.params))?;
    let mut out = Vec::new();
    while let Some(r) = rows.next()? {
        let id: i64 = r.get(0)?;
        let (width, height) = upright(r.get(2)?, r.get(3)?, r.get(4)?);
        out.push(BuildRow {
            id: u32::try_from(id).map_err(|_| CatalogError::IdRange(id))?,
            fp: r.get(1)?,
            width,
            height,
            rating: r.get(5)?,
            pick: r.get::<_, i8>(6)? == 1,
            taken_ms: r.get(7)?,
            keep: r.get(8)?,
            burst: r
                .get::<_, Option<i64>>(9)?
                .and_then(|g| u32::try_from(g).ok()),
        });
    }
    Ok(out)
}

pub fn photo_info(conn: &Connection, id: u32) -> Result<Option<PhotoInfo>> {
    let info = conn
        .query_row(
            "SELECT p.name, f.path, p.width, p.height, p.orientation, p.taken_ms, c.make, c.model, \
                    p.lens, p.iso, p.shutter, p.aperture, p.focal, p.rating, p.flag, p.label, \
                    p.missing, a.score, a.issues, \
                    (SELECT b.name FROM photos b WHERE b.id = a.grp AND a.grp <> p.id) \
             FROM photos p JOIN folders f ON f.id = p.folder_id \
             LEFT JOIN cameras c ON c.key = p.cam_key \
             LEFT JOIN analysis a ON a.photo_id = p.id WHERE p.id = ?",
            [id],
            |r| {
                let (width, height) = upright(r.get(2)?, r.get(3)?, r.get(4)?);
                let make: Option<String> = r.get(6)?;
                let model: Option<String> = r.get(7)?;
                Ok(PhotoInfo {
                    id,
                    name: r.get(0)?,
                    folder: r.get(1)?,
                    width,
                    height,
                    taken: r.get::<_, Option<i64>>(5)?.map(format_ms),
                    camera: camera_name(make.as_deref(), model.as_deref()),
                    lens: r.get(8)?,
                    iso: r.get(9)?,
                    shutter: r.get(10)?,
                    aperture: r.get(11)?,
                    focal: r.get(12)?,
                    rating: r.get(13)?,
                    flag: r.get(14)?,
                    label: r.get(15)?,
                    keywords: Vec::new(),
                    missing: r.get(16)?,
                    score: r.get(17)?,
                    issues: r.get::<_, Option<u8>>(18)?.unwrap_or(0),
                    best: r.get(19)?,
                })
            },
        )
        .optional()?;
    let Some(mut info) = info else {
        return Ok(None);
    };
    let mut stmt = conn.prepare(
        "SELECT k.name FROM photo_keywords pk JOIN keywords k ON k.id = pk.keyword_id \
         WHERE pk.photo_id = ? ORDER BY k.name COLLATE NOCASE",
    )?;
    info.keywords = stmt
        .query_map([id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Some(info))
}

/// "Nikon Z 6". The make is left out when the model already starts with its first word, as in
/// "Canon EOS R6" or "NIKON Z 6" (make "NIKON CORPORATION").
pub(crate) fn camera_name(make: Option<&str>, model: Option<&str>) -> Option<String> {
    let make = make.map(str::trim).filter(|s| !s.is_empty());
    let model = model.map(str::trim).filter(|s| !s.is_empty());
    match (make, model) {
        (Some(make), Some(model)) if starts_with_word(model, make) => Some(model.to_string()),
        (Some(make), Some(model)) => Some(format!("{make} {model}")),
        (one, other) => one.or(other).map(str::to_string),
    }
}

fn starts_with_word(model: &str, make: &str) -> bool {
    let word = make
        .split_whitespace()
        .next()
        .unwrap_or(make)
        .to_lowercase();
    model.to_lowercase().starts_with(&word)
}

#[cfg(test)]
#[path = "query_tests.rs"]
mod tests;
