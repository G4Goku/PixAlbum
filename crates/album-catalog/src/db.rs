//! The SQLite catalog: connection settings and schema migrations.

use std::path::Path;

use rusqlite::Connection;

use crate::error::{CatalogError, Result};

/// Each entry upgrades the schema by one version. Never edit a shipped migration: add a new one.
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/0001_init.sql"),
    include_str!("../migrations/0002_analysis.sql"),
];

/// The schema version this build writes (`PRAGMA user_version`).
pub const SCHEMA_VERSION: u32 = MIGRATIONS.len() as u32;

pub struct Catalog {
    conn: Connection,
}

impl Catalog {
    /// Opens (or creates) a catalog file and brings its schema up to date.
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        // WAL lets background jobs and the MCP server read while the UI writes.
        let mode: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))?;
        if !mode.eq_ignore_ascii_case("wal") {
            tracing::warn!(mode, "catalog is not in WAL mode");
        }
        Self::init(conn)
    }

    /// A throwaway catalog for tests.
    pub fn open_in_memory() -> Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(mut conn: Connection) -> Result<Self> {
        conn.execute_batch(
            "PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )?;
        migrate(&mut conn)?;
        Ok(Self { conn })
    }

    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn conn_mut(&mut self) -> &mut Connection {
        &mut self.conn
    }

    pub fn schema_version(&self) -> Result<u32> {
        Ok(self
            .conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))?)
    }

    /// Starts a write transaction that takes the write lock at once, so two writers (an import
    /// and the UI) wait for each other instead of failing when a read lock is upgraded.
    pub fn begin_write(&mut self) -> Result<rusqlite::Transaction<'_>> {
        Ok(self
            .conn
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?)
    }

    pub fn photo_count(&self) -> Result<u32> {
        crate::photos::count_photos(&self.conn)
    }
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let current: u32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if current > SCHEMA_VERSION {
        return Err(CatalogError::TooNew {
            found: current,
            known: SCHEMA_VERSION,
        });
    }
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(current as usize) {
        let version = index as u32 + 1;
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", version)?;
        tx.commit()?;
        tracing::info!(version, "catalog schema migrated");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrates_an_empty_database_to_the_latest_schema() {
        let catalog = Catalog::open_in_memory().unwrap();
        assert_eq!(catalog.schema_version().unwrap(), SCHEMA_VERSION);
        assert_eq!(catalog.photo_count().unwrap(), 0);
    }

    #[test]
    fn file_catalog_uses_wal_and_reopens_without_migrating_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("catalog.sqlite");
        drop(Catalog::open(&path).unwrap());
        let catalog = Catalog::open(&path).unwrap();
        let mode: String = catalog
            .conn()
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))
            .unwrap();
        assert_eq!(mode, "wal");
        assert_eq!(catalog.schema_version().unwrap(), SCHEMA_VERSION);
    }

    #[test]
    fn refuses_a_catalog_from_a_newer_version() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("catalog.sqlite");
        let conn = Connection::open(&path).unwrap();
        conn.pragma_update(None, "user_version", SCHEMA_VERSION + 1)
            .unwrap();
        drop(conn);
        assert!(matches!(
            Catalog::open(&path),
            Err(CatalogError::TooNew { .. })
        ));
    }

    #[test]
    fn rating_and_flag_are_range_checked() {
        let catalog = Catalog::open_in_memory().unwrap();
        let c = catalog.conn();
        c.execute("INSERT INTO folders (id, path) VALUES (1, 'D:/shoot')", [])
            .unwrap();
        let insert = |rating: i64, flag: i64| {
            c.execute(
                "INSERT INTO photos (folder_id, name, size, mtime_ms, fp, format, rating, flag, imported_ms)
                 VALUES (1, ?1, 1, 0, ?1, 'jpeg', ?2, ?3, 0)",
                rusqlite::params![format!("f{rating}{flag}"), rating, flag],
            )
        };
        assert!(insert(5, 1).is_ok());
        assert!(insert(6, 0).is_err());
        assert!(insert(0, 2).is_err());
    }
}
