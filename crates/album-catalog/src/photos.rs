//! Writing photos into the catalog. Listing and filtering arrive with the library view.

use std::collections::HashMap;

use rusqlite::{Connection, params};

use crate::error::Result;

/// One photo as import found it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NewPhoto {
    /// The folder's absolute path.
    pub folder: String,
    pub name: String,
    pub size: u64,
    pub mtime_ms: i64,
    pub fp: String,
    /// jpeg | png | tiff | webp
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub orientation: u8,
    pub captured_ms: Option<i64>,
    pub camera: Option<Camera>,
    pub lens: Option<String>,
    pub iso: Option<u32>,
    pub shutter: Option<String>,
    pub aperture: Option<f64>,
    pub focal: Option<f64>,
    /// 0–5
    pub rating: u8,
    /// red | yellow | green | blue | purple
    pub label: Option<String>,
    /// -1 reject, 0 none, 1 pick
    pub flag: i8,
    pub keywords: Vec<String>,
    /// 0 none, 1 embedded thumbnail cached
    pub preview_state: u8,
    pub imported_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Camera {
    pub make: Option<String>,
    pub model: Option<String>,
    pub serial: Option<String>,
}

impl Camera {
    /// `make|model|serial`, lower-cased: one row per physical camera, for time sync.
    pub fn key(&self) -> String {
        let part = |s: &Option<String>| s.as_deref().unwrap_or("").trim().to_lowercase();
        format!(
            "{}|{}|{}",
            part(&self.make),
            part(&self.model),
            part(&self.serial)
        )
    }
}

/// Inserts photos, remembering folder, camera and keyword ids between calls. Use one writer per
/// import; if a transaction rolls back, drop the writer with it.
#[derive(Debug, Default)]
pub struct PhotoWriter {
    folders: HashMap<String, i64>,
    camera_offsets: HashMap<String, i64>,
    keywords: HashMap<String, i64>,
}

impl PhotoWriter {
    /// Returns the new photo's id, or None when the catalog already has it (same fingerprint, or
    /// same folder and file name).
    pub fn insert(&mut self, conn: &Connection, p: &NewPhoto) -> Result<Option<i64>> {
        let folder_id = self.folder_id(conn, &p.folder)?;
        let (cam_key, offset_ms) = match &p.camera {
            Some(camera) => {
                let (key, offset) = self.camera(conn, camera)?;
                (Some(key), offset)
            }
            None => (None, 0),
        };
        let taken_ms = p.captured_ms.map(|c| c + offset_ms);
        let added = conn
            .prepare_cached(
                "INSERT INTO photos (folder_id, name, size, mtime_ms, fp, format, width, height,
                   orientation, captured_ms, taken_ms, cam_key, lens, iso, shutter, aperture, focal,
                   rating, label, flag, preview_state, imported_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
                   ?18, ?19, ?20, ?21, ?22)
                 ON CONFLICT DO NOTHING",
            )?
            .execute(params![
                folder_id,
                p.name,
                p.size as i64,
                p.mtime_ms,
                p.fp,
                p.format,
                p.width,
                p.height,
                p.orientation,
                p.captured_ms,
                taken_ms,
                cam_key,
                p.lens,
                p.iso,
                p.shutter,
                p.aperture,
                p.focal,
                p.rating.min(5),
                p.label,
                p.flag.clamp(-1, 1),
                p.preview_state,
                p.imported_ms,
            ])?;
        if added == 0 {
            return Ok(None);
        }
        let id = conn.last_insert_rowid();
        for keyword in &p.keywords {
            let keyword_id = self.keyword_id(conn, keyword)?;
            conn.prepare_cached(
                "INSERT INTO photo_keywords (photo_id, keyword_id) VALUES (?1, ?2)
                 ON CONFLICT DO NOTHING",
            )?
            .execute(params![id, keyword_id])?;
        }
        Ok(Some(id))
    }

    fn folder_id(&mut self, conn: &Connection, path: &str) -> Result<i64> {
        if let Some(&id) = self.folders.get(path) {
            return Ok(id);
        }
        conn.prepare_cached(
            "INSERT INTO folders (path) VALUES (?1) ON CONFLICT (path) DO NOTHING",
        )?
        .execute([path])?;
        let id = conn
            .prepare_cached("SELECT id FROM folders WHERE path = ?1")?
            .query_row([path], |r| r.get(0))?;
        self.folders.insert(path.to_string(), id);
        Ok(id)
    }

    /// The camera's key and its time-sync offset, adding the camera if it is new.
    fn camera(&mut self, conn: &Connection, camera: &Camera) -> Result<(String, i64)> {
        let key = camera.key();
        if let Some(&offset) = self.camera_offsets.get(&key) {
            return Ok((key, offset));
        }
        conn.prepare_cached(
            "INSERT INTO cameras (key, make, model, serial) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (key) DO NOTHING",
        )?
        .execute(params![key, camera.make, camera.model, camera.serial])?;
        let offset = conn
            .prepare_cached("SELECT offset_ms FROM cameras WHERE key = ?1")?
            .query_row([&key], |r| r.get(0))?;
        self.camera_offsets.insert(key.clone(), offset);
        Ok((key, offset))
    }

    fn keyword_id(&mut self, conn: &Connection, name: &str) -> Result<i64> {
        let folded = name.to_lowercase();
        if let Some(&id) = self.keywords.get(&folded) {
            return Ok(id);
        }
        conn.prepare_cached(
            "INSERT INTO keywords (name) VALUES (?1) ON CONFLICT (name) DO NOTHING",
        )?
        .execute([name])?;
        let id = conn
            .prepare_cached("SELECT id FROM keywords WHERE name = ?1")?
            .query_row([name], |r| r.get(0))?;
        self.keywords.insert(folded, id);
        Ok(id)
    }
}

pub fn count_photos(conn: &Connection) -> Result<u32> {
    Ok(conn.query_row("SELECT count(*) FROM photos", [], |r| r.get(0))?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Catalog;

    fn photo(name: &str, fp: &str) -> NewPhoto {
        NewPhoto {
            folder: "D:/Shoots/Wedding".into(),
            name: name.into(),
            size: 1000,
            mtime_ms: 1,
            fp: fp.into(),
            format: "jpeg".into(),
            width: 6000,
            height: 4000,
            orientation: 1,
            captured_ms: Some(1_000_000),
            camera: Some(Camera {
                make: Some("Canon".into()),
                model: Some("EOS R6".into()),
                serial: Some("0042".into()),
            }),
            lens: None,
            iso: Some(400),
            shutter: Some("1/200".into()),
            aperture: Some(2.8),
            focal: Some(85.0),
            rating: 3,
            label: Some("green".into()),
            flag: 0,
            keywords: vec!["Bride".into(), "bride".into(), "Stage".into()],
            preview_state: 0,
            imported_ms: 2,
        }
    }

    #[test]
    fn inserts_and_skips_duplicates_by_fingerprint_or_name() {
        let catalog = Catalog::open_in_memory().unwrap();
        let conn = catalog.conn();
        let mut w = PhotoWriter::default();
        assert!(w.insert(conn, &photo("A.JPG", "fp1")).unwrap().is_some());
        assert!(
            w.insert(conn, &photo("B.JPG", "fp1")).unwrap().is_none(),
            "same fp"
        );
        assert!(
            w.insert(conn, &photo("A.JPG", "fp2")).unwrap().is_none(),
            "same name"
        );
        assert_eq!(count_photos(conn).unwrap(), 1);
        let keywords: u32 = conn
            .query_row("SELECT count(*) FROM photo_keywords", [], |r| r.get(0))
            .unwrap();
        assert_eq!(keywords, 2, "Bride and bride are one keyword");
    }

    #[test]
    fn applies_the_camera_time_offset() {
        let catalog = Catalog::open_in_memory().unwrap();
        let conn = catalog.conn();
        let mut first = PhotoWriter::default();
        first.insert(conn, &photo("A.JPG", "fp1")).unwrap();
        conn.execute("UPDATE cameras SET offset_ms = 60000", [])
            .unwrap();
        let mut w = PhotoWriter::default();
        let id = w.insert(conn, &photo("B.JPG", "fp2")).unwrap().unwrap();
        let (captured, taken): (i64, i64) = conn
            .query_row(
                "SELECT captured_ms, taken_ms FROM photos WHERE id = ?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(taken - captured, 60_000);
        let key: String = conn
            .query_row("SELECT key FROM cameras", [], |r| r.get(0))
            .unwrap();
        assert_eq!(key, "canon|eos r6|0042");
    }
}
