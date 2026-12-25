//! Photo files that went missing: the check (on project open, and when the window comes back
//! into focus) and relinking from a folder. Both run on their own catalog connection, so the UI
//! keeps working; neither writes anything next to the photos.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use album_catalog::{Catalog, missing_count};
use album_core::{Error, IpcError};
use album_jobs::{CancelToken, JobHandle, JobKind};
use album_library::{LibraryError, check_files, relink};
use tauri::{AppHandle, Manager, State};
use tauri_specta::Event;

use crate::events::{FilesCheckedEvent, LibraryChangedEvent};
use crate::state::AppState;

/// One check at a time: a second request while one runs is dropped.
static CHECKING: AtomicBool = AtomicBool::new(false);

fn open_project(state: &AppState, action: &str) -> Result<(String, PathBuf), Error> {
    let guard = state.project();
    let project = guard
        .as_ref()
        .ok_or_else(|| Error::Conflict(format!("Open a project to {action}.")))?;
    Ok((
        project.root().to_string_lossy().into_owned(),
        project.catalog_path(),
    ))
}

/// Looks for every photo's file in the background. `FilesCheckedEvent` reports the missing
/// count; `LibraryChangedEvent` follows when any photo went missing or came back.
#[tauri::command]
pub async fn files_check(app: AppHandle, state: State<'_, AppState>) -> Result<(), IpcError> {
    let (project, catalog_path) = open_project(&state, "check its files")?;
    if CHECKING.swap(true, Ordering::AcqRel) {
        return Ok(());
    }
    let spawned = thread::Builder::new()
        .name("pixalbum-files".into())
        .spawn(move || {
            run_check(&app, &project, &catalog_path);
            CHECKING.store(false, Ordering::Release);
        });
    if let Err(err) = spawned {
        CHECKING.store(false, Ordering::Release);
        return Err(Error::internal(err).into());
    }
    Ok(())
}

fn run_check(app: &AppHandle, project: &str, catalog_path: &Path) {
    let result = Catalog::open(catalog_path)
        .map_err(LibraryError::from)
        .and_then(|mut catalog| {
            let check = check_files(&mut catalog, &CancelToken::new())?;
            Ok((check, catalog.photo_count().map_err(LibraryError::from)?))
        });
    let (check, photo_count) = match result {
        Ok(done) => done,
        Err(err) => {
            tracing::warn!(%err, "file check failed");
            return;
        }
    };
    if check.changed > 0 {
        tracing::info!(?check, "photo files changed");
        // Photos that came back may still need previews.
        let state = app.state::<AppState>();
        state.previews().ensure();
        // Missing photos are left out of the shoot pass.
        state.analysis().ensure();
        emit(
            app,
            LibraryChangedEvent {
                project: project.into(),
                photo_count,
            },
        );
    }
    emit(
        app,
        FilesCheckedEvent {
            project: project.into(),
            missing: check.missing,
        },
    );
}

/// Searches `folder` (and its subfolders) for the project's missing photos and returns the job
/// id. Found photos are pointed at their new place; files are only read.
#[tauri::command]
pub async fn files_relink(
    app: AppHandle,
    state: State<'_, AppState>,
    folder: String,
) -> Result<u32, IpcError> {
    let (project, catalog_path) = open_project(&state, "find its missing photos")?;
    let job = state
        .jobs()
        .try_start(JobKind::Relink, 0, "Looking for missing photos")
        .ok_or_else(|| Error::Conflict("Already looking for missing photos.".into()))?;
    let id = job.id();
    thread::Builder::new()
        .name("pixalbum-relink".into())
        .spawn(move || run_relink(&app, &project, &catalog_path, Path::new(&folder), &job))
        .map_err(Error::internal)?;
    Ok(id)
}

fn run_relink(app: &AppHandle, project: &str, catalog_path: &Path, folder: &Path, job: &JobHandle) {
    let result = Catalog::open(catalog_path)
        .map_err(LibraryError::from)
        .and_then(|mut catalog| {
            let summary = relink(&mut catalog, folder, job)?;
            let counts = (
                catalog.photo_count().map_err(LibraryError::from)?,
                missing_count(catalog.conn()).map_err(LibraryError::from)?,
            );
            Ok((summary, counts))
        });
    match result {
        Ok((summary, (photo_count, missing))) => {
            tracing::info!(?summary, "relink ended");
            job.finish(summary.message());
            if summary.found > 0 {
                let state = app.state::<AppState>();
                state.previews().ensure();
                // Missing photos are left out of the shoot pass.
                state.analysis().ensure();
                emit(
                    app,
                    LibraryChangedEvent {
                        project: project.into(),
                        photo_count,
                    },
                );
            }
            emit(
                app,
                FilesCheckedEvent {
                    project: project.into(),
                    missing,
                },
            );
        }
        Err(err) => {
            tracing::error!(%err, "relink failed");
            job.fail(format!("Could not look for missing photos: {err}"));
        }
    }
}

fn emit(app: &AppHandle, event: impl Event + serde::Serialize + Clone) {
    if let Err(err) = event.emit(app) {
        tracing::warn!(%err, "could not tell the UI about photo files");
    }
}
