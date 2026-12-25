//! Camera clocks: list the project's cameras and shift one so photos from every camera sort
//! together. A shift moves the photos' times, so the UI lists again after `LibraryChangedEvent`.

use album_catalog::{CameraInfo, TimeShift, list_cameras, match_moment, set_camera_offset};
use album_core::{Error, IpcError};
use tauri::{AppHandle, State};
use tauri_specta::Event;

use crate::events::LibraryChangedEvent;
use crate::state::AppState;

fn no_project() -> Error {
    Error::Conflict("Open a project to sync its cameras.".into())
}

#[tauri::command]
pub async fn cameras_list(state: State<'_, AppState>) -> Result<Vec<CameraInfo>, IpcError> {
    let guard = state.project();
    let project = guard.as_ref().ok_or_else(no_project)?;
    Ok(list_cameras(project.catalog().conn()).map_err(Error::from)?)
}

/// Sets a camera's shift in seconds (0 = its own clock). Returns the cameras as they are now.
#[tauri::command]
pub async fn camera_set_offset(
    app: AppHandle,
    state: State<'_, AppState>,
    key: String,
    offset_s: i32,
) -> Result<Vec<CameraInfo>, IpcError> {
    let mut guard = state.project();
    let project = guard.as_mut().ok_or_else(no_project)?;
    let catalog = project.catalog_mut();
    set_camera_offset(catalog.conn_mut(), &key, i64::from(offset_s) * 1000).map_err(Error::from)?;
    tracing::info!(offset_s, "camera shifted");
    let cameras = list_cameras(catalog.conn()).map_err(Error::from)?;
    let event = changed(project)?;
    drop(guard);
    emit(&app, event);
    // Bursts are found by time.
    state.analysis().ensure();
    Ok(cameras)
}

/// Lines up the camera of photo `shift` with the camera of photo `keep`, from two photos of the
/// same moment. With `apply` false it only says what it would do.
#[tauri::command]
pub async fn cameras_match(
    app: AppHandle,
    state: State<'_, AppState>,
    keep: u32,
    shift: u32,
    apply: bool,
) -> Result<TimeShift, IpcError> {
    let mut guard = state.project();
    let project = guard.as_mut().ok_or_else(no_project)?;
    let catalog = project.catalog_mut();
    let plan = match_moment(catalog.conn(), keep.into(), shift.into()).map_err(Error::from)?;
    if !apply {
        return Ok(plan);
    }
    set_camera_offset(catalog.conn_mut(), &plan.key, plan.offset_ms).map_err(Error::from)?;
    tracing::info!(change_s = plan.change_s, "camera lined up");
    let event = changed(project)?;
    drop(guard);
    emit(&app, event);
    state.analysis().ensure();
    Ok(plan)
}

fn changed(project: &album_catalog::Project) -> Result<LibraryChangedEvent, Error> {
    Ok(LibraryChangedEvent {
        project: project.root().to_string_lossy().into_owned(),
        photo_count: project.catalog().photo_count().map_err(Error::from)?,
    })
}

fn emit(app: &AppHandle, event: LibraryChangedEvent) {
    if let Err(err) = event.emit(app) {
        tracing::warn!(%err, "could not tell the UI about new times");
    }
}
