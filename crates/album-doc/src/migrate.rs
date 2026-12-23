//! Reading and writing album files across format versions. Each schema bump adds one step to
//! `MIGRATIONS` (rewriting the JSON of version n into n + 1) and a fixture file
//! `tests/fixtures/album-v<n>.json` that must keep loading.

use serde_json::Value;

use crate::error::{DocError, Result};
use crate::model::{Album, SCHEMA_VERSION};

/// One step per version: `MIGRATIONS[n - 1]` turns version n into n + 1.
type Migration = fn(&mut Value) -> Result<()>;
const MIGRATIONS: [Migration; (SCHEMA_VERSION - 1) as usize] = [];

/// Reads an album file of this or any older format, checking what readers rely on.
pub fn album_from_json(bytes: &[u8]) -> Result<Album> {
    album_from_value(serde_json::from_slice(bytes).map_err(DocError::damaged)?)
}

/// Same as [`album_from_json`], for an album already parsed (such as one inside a version).
pub fn album_from_value(mut value: Value) -> Result<Album> {
    let found = value
        .get("schema")
        .and_then(Value::as_u64)
        .ok_or_else(|| DocError::damaged("no format version"))?;
    let found = u32::try_from(found).unwrap_or(u32::MAX);
    if found > SCHEMA_VERSION {
        return Err(DocError::TooNew {
            found,
            known: SCHEMA_VERSION,
        });
    }
    if found == 0 {
        return Err(DocError::damaged("format version 0"));
    }
    for (step, migrate) in MIGRATIONS.iter().enumerate().skip(found as usize - 1) {
        migrate(&mut value)?;
        value["schema"] = Value::from(step as u32 + 2);
    }
    let album: Album = serde_json::from_value(value).map_err(DocError::damaged)?;
    album.check()?;
    Ok(album)
}

/// The album as pretty JSON (diff-friendly), always in the current format.
pub fn album_to_json(album: &Album) -> Vec<u8> {
    let mut out = serde_json::to_vec_pretty(album).expect("albums always serialize");
    out.push(b'\n');
    out
}
