//! Photos as rows, a page at a time, and counts for the whole library: what MCP's `photos` and
//! `status` tools show. The Library view uses the columns in `query.rs` instead.

use rusqlite::{Connection, params_from_iter, types::Value};

use crate::error::Result;
use crate::filter;
use crate::query::{PhotoSort, camera_name, order_by, upright};

/// One photo, with what a text table can show about it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PhotoRow {
    pub id: i64,
    pub name: String,
    pub folder: String,
    /// Capture time with the camera's shift, local wall-clock ms (see `civil`).
    pub taken_ms: Option<i64>,
    pub rating: u8,
    /// -1 reject, 0 none, 1 pick.
    pub flag: i8,
    pub label: Option<String>,
    pub camera: Option<String>,
    /// Upright size in pixels; 0 when unknown.
    pub width: u32,
    pub height: u32,
    /// Sorted by name.
    pub keywords: Vec<String>,
    pub missing: bool,
}

/// One page of photos matching a filter, and how many match in all.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PhotoPage {
    pub rows: Vec<PhotoRow>,
    pub total: u32,
}

/// The photos matching `filter`, in order, from `offset`, at most `limit` of them.
pub fn photo_rows(
    conn: &Connection,
    filter: &str,
    sort: PhotoSort,
    descending: bool,
    offset: u32,
    limit: u32,
) -> Result<PhotoPage> {
    let f = filter::parse(filter)?;
    let total: u32 = conn.query_row(
        &format!("SELECT COUNT(*) FROM photos p WHERE {}", f.sql),
        params_from_iter(f.params.iter()),
        |r| r.get(0),
    )?;
    let sql = format!(
        "SELECT p.id, p.name, fo.path, p.taken_ms, p.rating, p.flag, p.label, c.make, c.model, \
                p.width, p.height, p.orientation, p.missing, \
                (SELECT group_concat(name, char(9)) FROM \
                   (SELECT k.name FROM photo_keywords pk JOIN keywords k ON k.id = pk.keyword_id \
                    WHERE pk.photo_id = p.id ORDER BY k.name COLLATE NOCASE)) \
         FROM photos p JOIN folders fo ON fo.id = p.folder_id \
         LEFT JOIN cameras c ON c.key = p.cam_key \
         WHERE {} ORDER BY {} LIMIT ? OFFSET ?",
        f.sql,
        order_by(sort, descending)
    );
    let mut params = f.params;
    params.push(Value::Integer(i64::from(limit)));
    params.push(Value::Integer(i64::from(offset)));
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt
        .query_map(params_from_iter(params), |r| {
            let make: Option<String> = r.get(7)?;
            let model: Option<String> = r.get(8)?;
            let (width, height) = upright(r.get(9)?, r.get(10)?, r.get(11)?);
            let keywords: Option<String> = r.get(13)?;
            Ok(PhotoRow {
                id: r.get(0)?,
                name: r.get(1)?,
                folder: r.get(2)?,
                taken_ms: r.get(3)?,
                rating: r.get(4)?,
                flag: r.get(5)?,
                label: r.get(6)?,
                camera: camera_name(make.as_deref(), model.as_deref()),
                width,
                height,
                keywords: keywords
                    .map(|k| k.split('\t').map(str::to_string).collect())
                    .unwrap_or_default(),
                missing: r.get(12)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(PhotoPage { rows, total })
}

/// How many photos the library has, and how many of them are marked or need attention.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LibraryCounts {
    pub photos: u32,
    pub picks: u32,
    pub rejects: u32,
    /// With one star or more.
    pub rated: u32,
    pub labelled: u32,
    pub missing: u32,
    /// Still without their 2048 px preview.
    pub without_preview: u32,
}

pub fn library_counts(conn: &Connection) -> Result<LibraryCounts> {
    Ok(conn.query_row(
        "SELECT COUNT(*), TOTAL(flag = 1), TOTAL(flag = -1), TOTAL(rating > 0), \
                TOTAL(label IS NOT NULL), TOTAL(missing), TOTAL(preview_state < 3) \
         FROM photos",
        [],
        |r| {
            let n = |i: usize| r.get::<_, f64>(i).map(|v| v as u32);
            Ok(LibraryCounts {
                photos: r.get(0)?,
                picks: n(1)?,
                rejects: n(2)?,
                rated: n(3)?,
                labelled: n(4)?,
                missing: n(5)?,
                without_preview: n(6)?,
            })
        },
    )?)
}

#[cfg(test)]
#[path = "rows_tests.rs"]
mod tests;
