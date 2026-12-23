//! Library commands: importing photos and putting on-screen thumbnails first. Browsing is in
//! `photos.rs`; marking arrives in a later increment.

use std::path::{Path, PathBuf};
use std::thread;

use album_catalog::Catalog;
use album_core::{Error, IpcError};
use album_jobs::{JobHandle, JobKind};
use album_library::{ImportOptions, LibraryError, import};
use tauri::{AppHandle, Manager, State};
use tauri_specta::Event;

use crate::events::LibraryChangedEvent;
use crate::state::AppState;

/// Starts importing `paths` (folders or single photos) into the open project and returns the
/// job id. Progress arrives as `JobProgressEvent`, new photos as `LibraryChangedEvent`.
/// Originals are only read: nothing is written next to them.
#[tauri::command]
pub async fn import_start(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
    recursive: bool,
) -> Result<u32, IpcError> {
    if paths.is_empty() {
        return Err(Error::InvalidInput("Choose a folder or photos to import.".into()).into());
    }
    let (project, catalog_path) = {
        let guard = state.project();
        let open = guard
            .as_ref()
            .ok_or_else(|| Error::Conflict("Open a project before importing photos.".into()))?;
        (
            open.root().to_string_lossy().into_owned(),
            open.catalog_path(),
        )
    };
    let cache_dir = state.cache_dir().to_path_buf();
    let job = state
        .jobs()
        .try_start(JobKind::Import, 0, "Starting import")
        .ok_or_else(|| {
            Error::Conflict("An import is already running. Wait for it or cancel it first.".into())
        })?;
    let id = job.id();
    let opts = ImportOptions {
        sources: paths.into_iter().map(PathBuf::from).collect(),
        recursive,
        cache_dir: Some(cache_dir),
    };
    // A dedicated thread: the import has its own reader threads and must not hold up the async
    // runtime. If spawning fails, the dropped handle marks the job failed.
    thread::Builder::new()
        .name("pixalbum-import".into())
        .spawn(move || run_import(&app, &catalog_path, &project, &opts, &job))
        .map_err(Error::internal)?;
    Ok(id)
}

/// Runs on its own connection, so the UI's queries keep working while photos are written.
fn run_import(
    app: &AppHandle,
    catalog_path: &Path,
    project: &str,
    opts: &ImportOptions,
    job: &JobHandle,
) {
    tracing::info!(
        sources = opts.sources.len(),
        opts.recursive,
        "import started"
    );
    let previews = app.state::<AppState>().previews().clone();
    let notify = |photo_count| {
        // Thumbnails start with the first batch, not after the whole import.
        previews.ensure();
        let event = LibraryChangedEvent {
            project: project.to_owned(),
            photo_count,
        };
        if let Err(err) = event.emit(app) {
            tracing::warn!(%err, "could not tell the UI about new photos");
        }
    };
    let result = Catalog::open(catalog_path)
        .map_err(LibraryError::from)
        .and_then(|mut catalog| import(&mut catalog, opts, job, notify));
    match result {
        Ok(summary) => {
            tracing::info!(?summary, "import ended");
            job.finish(summary.message());
        }
        Err(err) => {
            tracing::error!(%err, "import failed");
            job.fail(format!("Import failed: {err}"));
        }
    }
}

/// The photos now on screen: their thumbnails are made next. Replaces the previous list.
#[tauri::command]
pub async fn thumbs_prioritize(state: State<'_, AppState>, ids: Vec<u32>) -> Result<(), IpcError> {
    let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
    state.previews().prioritize(&ids);
    Ok(())
}
