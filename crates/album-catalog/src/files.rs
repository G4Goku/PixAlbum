//! Where each photo's file is, which files are missing, and moving photos to where they were
//! found again (relink). Only the catalog changes; photo files are never touched.

use std::path::{Path, PathBuf};

use rusqlite::{Connection, params};

use crate::error::Result;

/// One photo's file as the catalog knows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhotoFile {
    pub id: i64,
    pub folder: PathBuf,
    pub name: String,
    pub missing: bool,
}

impl PhotoFile {
    pub fn path(&self) -> PathBuf {
        self.folder.join(&self.name)
    }
}

/// Every photo's file, grouped by folder.
pub fn photo_files(conn: &Connection) -> Result<Vec<PhotoFile>> {
    let mut stmt = conn.prepare(
        "SELECT p.id, f.path, p.name, p.missing FROM photos p JOIN folders f ON f.id = p.folder_id \
         ORDER BY f.path, p.name",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(PhotoFile {
            id: r.get(0)?,
            folder: PathBuf::from(r.get::<_, String>(1)?),
            name: r.get(2)?,
            missing: r.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Marks photos missing or found, in one transaction.
pub fn set_missing(conn: &mut Connection, missing: &[i64], found: &[i64]) -> Result<()> {
    let tx = conn.transaction()?;
    {
        let mut stmt = tx.prepare("UPDATE photos SET missing = ?2 WHERE id = ?1")?;
        for id in missing {
            stmt.execute(params![id, 1])?;
        }
        for id in found {
            stmt.execute(params![id, 0])?;
        }
    }
    tx.commit()?;
    Ok(())
}

pub fn missing_count(conn: &Connection) -> Result<u32> {
    Ok(
        conn.query_row("SELECT COUNT(*) FROM photos WHERE missing = 1", [], |r| {
            r.get(0)
        })?,
    )
}

/// What relinking needs to recognise a missing photo: its size and fingerprint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingPhoto {
    pub id: i64,
    pub size: u64,
    pub fp: String,
}

pub fn missing_photos(conn: &Connection) -> Result<Vec<MissingPhoto>> {
    let mut stmt = conn.prepare("SELECT id, size, fp FROM photos WHERE missing = 1 ORDER BY id")?;
    let rows = stmt.query_map([], |r| {
        Ok(MissingPhoto {
            id: r.get(0)?,
            size: r.get::<_, i64>(1)? as u64,
            fp: r.get(2)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Points photos at the files where they were found and clears `missing`. A photo whose new
/// folder already has a photo of that name stays as it was. Returns how many moved.
pub fn relink_photos(conn: &mut Connection, moves: &[(i64, PathBuf)]) -> Result<u32> {
    let tx = conn.transaction()?;
    let mut moved = 0;
    for (id, path) in moves {
        let (Some(folder), Some(name)) = (path.parent(), path.file_name()) else {
            continue;
        };
        let folder_id = folder_id(&tx, folder)?;
        moved += tx.execute(
            "UPDATE OR IGNORE photos SET folder_id = ?2, name = ?3, missing = 0 WHERE id = ?1",
            params![id, folder_id, name.to_string_lossy()],
        )? as u32;
    }
    tx.commit()?;
    Ok(moved)
}

/// What an export needs of a photo: its file, its size as stored, its orientation, and
/// whether it was missing at the last check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhotoSource {
    pub id: i64,
    pub path: PathBuf,
    pub width: u32,
    pub height: u32,
    /// EXIF 1..8.
    pub orientation: u8,
    pub missing: bool,
}

/// The photos among `ids` that the catalog has, in the order asked.
pub fn photo_sources(conn: &Connection, ids: &[i64]) -> Result<Vec<PhotoSource>> {
    let mut stmt = conn.prepare_cached(
        "SELECT f.path, p.name, p.width, p.height, p.orientation, p.missing \
         FROM photos p JOIN folders f ON f.id = p.folder_id WHERE p.id = ?1",
    )?;
    let mut out = Vec::with_capacity(ids.len());
    for &id in ids {
        let found = stmt.query_row([id], |r| {
            Ok(PhotoSource {
                id,
                path: PathBuf::from(r.get::<_, String>(0)?).join(r.get::<_, String>(1)?),
                width: r.get(2)?,
                height: r.get(3)?,
                orientation: r.get(4)?,
                missing: r.get(5)?,
            })
        });
        match found {
            Ok(p) => out.push(p),
            Err(rusqlite::Error::QueryReturnedNoRows) => {}
            Err(e) => return Err(e.into()),
        }
    }
    Ok(out)
}

/// Every folder photos were imported from.
pub fn library_folders(conn: &Connection) -> Result<Vec<PathBuf>> {
    let mut stmt = conn.prepare("SELECT path FROM folders ORDER BY path")?;
    let rows = stmt.query_map([], |r| Ok(PathBuf::from(r.get::<_, String>(0)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

fn folder_id(conn: &Connection, folder: &Path) -> Result<i64> {
    let path = folder.to_string_lossy();
    conn.prepare_cached("INSERT INTO folders (path) VALUES (?1) ON CONFLICT (path) DO NOTHING")?
        .execute([&path])?;
    Ok(conn
        .prepare_cached("SELECT id FROM folders WHERE path = ?1")?
        .query_row([&path], |r| r.get(0))?)
}

#[cfg(test)]
#[path = "files_tests.rs"]
mod tests;
