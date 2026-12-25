//! Photo checks (Step 8A): each photo's measured preview, and the shoot pass's verdict on it.
//! The measuring lives in `album-imaging`; these are plain rows, so the catalog needs no imaging.

use rusqlite::{Connection, params};

use crate::{PREVIEW_READY, Result};

/// The issue bits the shoot pass sets (as `album_imaging::judge` does) and their filter words.
pub const ISSUES: [(u8, &str); 5] = [
    (1, "soft"),
    (2, "dark"),
    (4, "bright"),
    (8, "noisy"),
    (16, "dup"),
];
/// The bits that are faults of the photo itself: all but `dup`.
pub const FAULTS: u8 = 15;
/// An extra shot of a burst: another photo of the same moment is better.
pub const DUP: u8 = 16;

/// A photo whose preview is ready but not yet measured by this analysis version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingAnalysis {
    pub id: i64,
    /// The preview cache key.
    pub fp: String,
}

/// What was measured on one photo's preview.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Measure {
    pub sharp: f32,
    pub acuity: f32,
    pub luma: f32,
    pub shadows: f32,
    pub highlights: f32,
    pub clip_high: f32,
    pub clip_low: f32,
    pub noise: f32,
    pub hash: u64,
}

/// A measured photo, as the shoot pass reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct ShootRow {
    pub id: i64,
    pub taken_ms: Option<i64>,
    pub measure: Measure,
    pub verdict: Verdict,
}

/// The shoot pass's result for one photo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Verdict {
    /// 0..100; None until the shoot pass has run.
    pub score: Option<u8>,
    /// `album_imaging::judge` bits.
    pub issues: u8,
    /// The best photo of its burst (itself when it is the best); None when alone.
    pub group: Option<i64>,
}

/// How many photos are checked, and how many are waiting (their preview is not made yet, or
/// they are not measured yet). Missing photos count in neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AnalysisCounts {
    pub analysed: u32,
    pub waiting: u32,
}

/// Photos with a ready preview and no row of `version` or newer, in import order.
pub fn pending_analysis(conn: &Connection, version: u32) -> Result<Vec<PendingAnalysis>> {
    let mut stmt = conn.prepare_cached(
        "SELECT p.id, p.fp FROM photos p LEFT JOIN analysis a ON a.photo_id = p.id
         WHERE p.preview_state >= ?1 AND p.missing = 0 AND (a.version IS NULL OR a.version < ?2)
         ORDER BY p.id",
    )?;
    let rows = stmt.query_map(params![PREVIEW_READY, version], |r| {
        Ok(PendingAnalysis {
            id: r.get(0)?,
            fp: r.get(1)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Stores measures. A photo measured again keeps its verdict until the next shoot pass. Call
/// inside a write transaction for batches.
pub fn save_measures(conn: &Connection, version: u32, rows: &[(i64, Measure)]) -> Result<()> {
    let mut stmt = conn.prepare_cached(
        "INSERT INTO analysis (photo_id, version, sharp, acuity, luma, shadows, highlights,
                               clip_high, clip_low, noise, hash)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
         ON CONFLICT (photo_id) DO UPDATE SET
           version = ?2, sharp = ?3, acuity = ?4, luma = ?5, shadows = ?6, highlights = ?7,
           clip_high = ?8, clip_low = ?9, noise = ?10, hash = ?11",
    )?;
    for (id, m) in rows {
        stmt.execute(params![
            id,
            version,
            m.sharp,
            m.acuity,
            m.luma,
            m.shadows,
            m.highlights,
            m.clip_high,
            m.clip_low,
            m.noise,
            // The bits as they are: SQLite integers are signed.
            m.hash.cast_signed(),
        ])?;
    }
    Ok(())
}

/// Every measured photo that is not missing, in time order (photos without a time last, by id).
pub fn shoot_rows(conn: &Connection) -> Result<Vec<ShootRow>> {
    let mut stmt = conn.prepare_cached(
        "SELECT p.id, p.taken_ms, a.sharp, a.acuity, a.luma, a.shadows, a.highlights,
                a.clip_high, a.clip_low, a.noise, a.hash, a.score, a.issues, a.grp
         FROM analysis a JOIN photos p ON p.id = a.photo_id
         WHERE p.missing = 0
         ORDER BY p.taken_ms IS NULL, p.taken_ms, p.id",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(ShootRow {
            id: r.get(0)?,
            taken_ms: r.get(1)?,
            measure: Measure {
                sharp: r.get(2)?,
                acuity: r.get(3)?,
                luma: r.get(4)?,
                shadows: r.get(5)?,
                highlights: r.get(6)?,
                clip_high: r.get(7)?,
                clip_low: r.get(8)?,
                noise: r.get(9)?,
                hash: r.get::<_, i64>(10)?.cast_unsigned(),
            },
            verdict: Verdict {
                score: r.get(11)?,
                issues: r.get(12)?,
                group: r.get(13)?,
            },
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Stores verdicts. Call inside a write transaction for batches.
pub fn save_verdicts(conn: &Connection, rows: &[(i64, Verdict)]) -> Result<()> {
    let mut stmt = conn.prepare_cached(
        "UPDATE analysis SET score = ?2, issues = ?3, grp = ?4 WHERE photo_id = ?1",
    )?;
    for (id, v) in rows {
        stmt.execute(params![id, v.score, v.issues, v.group])?;
    }
    Ok(())
}

/// How far the checks have got for the photos that are not missing.
pub fn analysis_counts(conn: &Connection, version: u32) -> Result<AnalysisCounts> {
    let mut stmt = conn.prepare_cached(
        "SELECT COUNT(a.photo_id), COUNT(*) - COUNT(a.photo_id)
         FROM photos p LEFT JOIN analysis a ON a.photo_id = p.id AND a.version >= ?1
         WHERE p.missing = 0",
    )?;
    Ok(stmt.query_row([version], |r| {
        Ok(AnalysisCounts {
            analysed: r.get(0)?,
            waiting: r.get(1)?,
        })
    })?)
}

#[cfg(test)]
#[path = "analysis_tests.rs"]
mod tests;
