//! Camera clocks. Each camera body has an offset added to its EXIF times, so photos from several
//! cameras sort together. `photos.taken_ms` holds the shifted time, so sorting and filtering by
//! time stay plain indexed queries.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use specta::Type;

use crate::civil::format_ms;
use crate::error::{CatalogError, Result};
use crate::query::camera_name;

/// The largest shift accepted: ten years, for a camera whose clock was never set.
pub const MAX_OFFSET_MS: i64 = 10 * 366 * 86_400_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CameraInfo {
    pub key: String,
    /// "Nikon Z 6"; when two bodies share a name, the end of the serial number is added.
    pub name: String,
    pub photos: u32,
    /// Shift added to the camera's clock, in whole seconds.
    pub offset_s: i32,
    /// First and last capture time after the shift, "YYYY-MM-DD HH:MM:SS".
    pub first: Option<String>,
    pub last: Option<String>,
}

/// The cameras that took photos in this project, most photos first.
pub fn list_cameras(conn: &Connection) -> Result<Vec<CameraInfo>> {
    let mut stmt = conn.prepare(
        "SELECT c.key, c.make, c.model, c.serial, c.offset_ms, COUNT(p.id), MIN(p.taken_ms), \
                MAX(p.taken_ms) \
         FROM cameras c JOIN photos p ON p.cam_key = c.key \
         GROUP BY c.key ORDER BY COUNT(p.id) DESC, c.key",
    )?;
    let rows = stmt.query_map([], |r| {
        let make: Option<String> = r.get(1)?;
        let model: Option<String> = r.get(2)?;
        let serial: Option<String> = r.get(3)?;
        let offset_ms: i64 = r.get(4)?;
        let info = CameraInfo {
            key: r.get(0)?,
            name: camera_name(make.as_deref(), model.as_deref())
                .unwrap_or_else(|| "Unknown camera".into()),
            photos: r.get(5)?,
            offset_s: seconds(offset_ms),
            first: r.get::<_, Option<i64>>(6)?.map(format_ms),
            last: r.get::<_, Option<i64>>(7)?.map(format_ms),
        };
        Ok((info, serial))
    })?;
    let rows = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(tell_apart(rows))
}

/// Two bodies of the same model: add the serial's last four characters, or a number.
fn tell_apart(rows: Vec<(CameraInfo, Option<String>)>) -> Vec<CameraInfo> {
    let mut counts: HashMap<String, u32> = HashMap::new();
    for (info, _) in &rows {
        *counts.entry(info.name.clone()).or_default() += 1;
    }
    let mut seen: HashMap<String, u32> = HashMap::new();
    rows.into_iter()
        .map(|(mut info, serial)| {
            if counts[&info.name] > 1 {
                let n = seen.entry(info.name.clone()).or_default();
                *n += 1;
                let tail = serial
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.chars().rev().take(4).collect::<Vec<_>>())
                    .map(|c| c.into_iter().rev().collect::<String>());
                info.name = match tail {
                    Some(tail) => format!("{} (…{tail})", info.name),
                    None => format!("{} ({n})", info.name),
                };
            }
            info
        })
        .collect()
}

/// Sets a camera's shift and moves its photos' times. Returns how many photos it took.
pub fn set_camera_offset(conn: &mut Connection, key: &str, offset_ms: i64) -> Result<u32> {
    if offset_ms.abs() > MAX_OFFSET_MS {
        return Err(CatalogError::Invalid(
            "A camera can be shifted by up to ten years.".into(),
        ));
    }
    let tx = conn.transaction()?;
    let known = tx.execute(
        "UPDATE cameras SET offset_ms = ?1 WHERE key = ?2",
        params![offset_ms, key],
    )?;
    if known == 0 {
        return Err(CatalogError::Invalid(
            "That camera is not in this project.".into(),
        ));
    }
    tx.execute(
        "UPDATE photos SET taken_ms = captured_ms + ?1 WHERE cam_key = ?2",
        params![offset_ms, key],
    )?;
    let photos = tx.query_row(
        "SELECT COUNT(*) FROM photos WHERE cam_key = ?1",
        [key],
        |r| r.get(0),
    )?;
    tx.commit()?;
    Ok(photos)
}

/// How to line up one camera with another from two photos of the same moment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TimeShift {
    /// The camera that moves.
    pub key: String,
    pub camera: String,
    /// Its new total shift, and how far that is from the current one, in whole seconds.
    pub offset_s: i32,
    pub change_s: i32,
    /// Its photos, all of which move.
    pub photos: u32,
    #[serde(skip)]
    pub offset_ms: i64,
}

impl TimeShift {
    /// "Shifted Canon EOS R6 by -8:00:00 (412 photos)".
    pub fn message(&self) -> String {
        let photos = if self.photos == 1 {
            "1 photo".to_string()
        } else {
            format!("{} photos", self.photos)
        };
        format!(
            "Shifted {} by {} ({photos})",
            self.camera,
            format_offset(i64::from(self.change_s) * 1000)
        )
    }
}

/// The shift that gives photo `shift` the same time as photo `keep`, whose camera stays as it is.
pub fn match_moment(conn: &Connection, keep: i64, shift: i64) -> Result<TimeShift> {
    let kept = moment(conn, keep)?;
    let moved = moment(conn, shift)?;
    let (Some(kept_key), Some(moved_key)) = (&kept.cam_key, &moved.cam_key) else {
        return Err(CatalogError::Invalid(
            "Both photos need camera details (EXIF) to line up their cameras.".into(),
        ));
    };
    if kept_key == moved_key {
        return Err(CatalogError::Invalid(
            "Both photos are from the same camera. Pick one photo from each camera.".into(),
        ));
    }
    let (Some(kept_taken), Some(moved_captured)) = (kept.taken_ms, moved.captured_ms) else {
        return Err(CatalogError::Invalid(
            "Both photos need a capture time to line up their cameras.".into(),
        ));
    };
    let offset_ms = kept_taken - moved_captured;
    let cameras = list_cameras(conn)?;
    let camera = cameras.iter().find(|c| &c.key == moved_key);
    Ok(TimeShift {
        key: moved_key.clone(),
        camera: camera.map_or_else(|| "Unknown camera".into(), |c| c.name.clone()),
        offset_s: seconds(offset_ms),
        change_s: seconds(offset_ms - moved.offset_ms),
        photos: camera.map_or(0, |c| c.photos),
        offset_ms,
    })
}

struct Moment {
    cam_key: Option<String>,
    captured_ms: Option<i64>,
    taken_ms: Option<i64>,
    offset_ms: i64,
}

fn moment(conn: &Connection, id: i64) -> Result<Moment> {
    conn.query_row(
        "SELECT p.cam_key, p.captured_ms, p.taken_ms, COALESCE(c.offset_ms, 0) \
         FROM photos p LEFT JOIN cameras c ON c.key = p.cam_key WHERE p.id = ?1",
        [id],
        |r| {
            Ok(Moment {
                cam_key: r.get(0)?,
                captured_ms: r.get(1)?,
                taken_ms: r.get(2)?,
                offset_ms: r.get(3)?,
            })
        },
    )
    .optional()?
    .ok_or(CatalogError::IdRange(id))
}

fn seconds(ms: i64) -> i32 {
    (ms as f64 / 1000.0).round() as i32
}

/// "+0:03:12", "-8:00:00", "+2d 1:00:00".
pub fn format_offset(ms: i64) -> String {
    let sign = if ms < 0 { '-' } else { '+' };
    let total = (ms.abs() + 500) / 1000;
    let (days, rest) = (total / 86_400, total % 86_400);
    let clock = format!("{}:{:02}:{:02}", rest / 3600, rest % 3600 / 60, rest % 60);
    if days > 0 {
        format!("{sign}{days}d {clock}")
    } else {
        format!("{sign}{clock}")
    }
}

#[cfg(test)]
#[path = "cameras_tests.rs"]
mod tests;
