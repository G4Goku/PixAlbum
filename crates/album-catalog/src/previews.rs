//! Preview bookkeeping: which photos still need previews, and marking them done.
//! `photos.preview_state`: 0 none, 1 embedded thumbnail cached, 2 thumbnail, 3 preview + thumbnail.

use std::path::PathBuf;

use rusqlite::{Connection, OptionalExtension, params};

use crate::Result;

/// Previews and thumbnails are both made.
pub const PREVIEW_READY: u8 = 3;

/// A photo whose previews are still to be made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingPreview {
    pub id: i64,
    pub path: PathBuf,
    pub fp: String,
    pub orientation: u8,
}

/// Photos without a finished preview, in import order. Missing files are left out.
pub fn pending_previews(conn: &Connection) -> Result<Vec<PendingPreview>> {
    let mut stmt = conn.prepare_cached(
        "SELECT p.id, f.path, p.name, p.fp, p.orientation
         FROM photos p JOIN folders f ON f.id = p.folder_id
         WHERE p.preview_state < ?1 AND p.missing = 0
         ORDER BY p.id",
    )?;
    let rows = stmt.query_map([PREVIEW_READY], |r| {
        let folder: String = r.get(1)?;
        let name: String = r.get(2)?;
        Ok(PendingPreview {
            id: r.get(0)?,
            path: PathBuf::from(folder).join(name),
            fp: r.get(3)?,
            orientation: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Sets the preview state of these photos. Call inside a write transaction for batches.
pub fn set_preview_state(conn: &Connection, ids: &[i64], state: u8) -> Result<()> {
    let mut stmt = conn.prepare_cached("UPDATE photos SET preview_state = ?1 WHERE id = ?2")?;
    for id in ids {
        stmt.execute(params![state, id])?;
    }
    Ok(())
}

/// A photo's fingerprint (its cache key) and preview state, for serving cached images.
pub fn preview_key(conn: &Connection, id: i64) -> Result<Option<(String, u8)>> {
    let mut stmt = conn.prepare_cached("SELECT fp, preview_state FROM photos WHERE id = ?1")?;
    Ok(stmt
        .query_row([id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Catalog, NewPhoto, PhotoWriter};

    fn photo(name: &str, fp: &str, preview_state: u8) -> NewPhoto {
        NewPhoto {
            folder: "D:/shoot".into(),
            name: name.into(),
            fp: fp.into(),
            format: "jpeg".into(),
            orientation: 6,
            preview_state,
            ..NewPhoto::default()
        }
    }

    #[test]
    fn lists_photos_until_their_previews_are_ready() {
        let catalog = Catalog::open_in_memory().unwrap();
        let conn = catalog.conn();
        let mut writer = PhotoWriter::default();
        let a = writer
            .insert(conn, &photo("A.JPG", "aa", 1))
            .unwrap()
            .unwrap();
        let b = writer
            .insert(conn, &photo("B.JPG", "bb", 0))
            .unwrap()
            .unwrap();
        writer
            .insert(conn, &photo("C.JPG", "cc", PREVIEW_READY))
            .unwrap();

        let pending = pending_previews(conn).unwrap();
        assert_eq!(pending.iter().map(|p| p.id).collect::<Vec<_>>(), [a, b]);
        assert_eq!(pending[0].path, PathBuf::from("D:/shoot").join("A.JPG"));
        assert_eq!(pending[0].orientation, 6);

        set_preview_state(conn, &[a], PREVIEW_READY).unwrap();
        assert_eq!(pending_previews(conn).unwrap().len(), 1);
        assert_eq!(
            preview_key(conn, a).unwrap(),
            Some(("aa".into(), PREVIEW_READY))
        );
        assert_eq!(preview_key(conn, 999).unwrap(), None);
    }
}
