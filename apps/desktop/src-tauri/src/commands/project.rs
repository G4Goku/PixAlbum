//! Project commands: create, open, close, and the recent-projects list.
//! They run off the main thread (`async`) so a slow disk never freezes the window.

use std::path::{Path, PathBuf};

use album_catalog::{Project, ProjectInfo, RecentProject, looks_cloud_synced};
use album_core::{Error, IpcError};
use tauri::{AppHandle, Manager, State};

use super::albums::close_album;
use crate::state::AppState;

const APP_TITLE: &str = "PixAlbum";

/// Creates `<parent>/<name>.pxa` and opens it.
#[tauri::command]
pub async fn project_create(
    app: AppHandle,
    state: State<'_, AppState>,
    parent: String,
    name: String,
) -> Result<ProjectInfo, IpcError> {
    let project = Project::create(Path::new(&parent), &name).map_err(Error::from)?;
    Ok(activate(&app, &state, project)?)
}

/// Opens a project from its `.pxa` folder. The open project, if any, is closed first.
#[tauri::command]
pub async fn project_open(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<ProjectInfo, IpcError> {
    let project = Project::open(Path::new(&path)).map_err(Error::from)?;
    Ok(activate(&app, &state, project)?)
}

/// The open project, or `null` when none is open.
#[tauri::command]
pub async fn project_current(state: State<'_, AppState>) -> Result<Option<ProjectInfo>, IpcError> {
    let guard = state.project();
    Ok(guard
        .as_ref()
        .map(|p| p.info().map_err(Error::from))
        .transpose()?)
}

#[tauri::command]
pub async fn project_close(app: AppHandle, state: State<'_, AppState>) -> Result<(), IpcError> {
    // Imports and previews belong to the project; they stop at their next checkpoint.
    state.jobs().cancel_all();
    crate::commands::share::stop_share(&app);
    state.previews().set_project(None);
    state.analysis().set_project(None);
    close_album(&state);
    let closed = state.project().take();
    state.marks().clear();
    if let Some(project) = closed {
        tracing::info!(path = %project.root().display(), "project closed");
    }
    set_title(&app, None);
    Ok(())
}

/// Recently opened projects, newest first, each marked with whether its folder still exists.
#[tauri::command]
pub async fn project_recent(state: State<'_, AppState>) -> Result<Vec<RecentProject>, IpcError> {
    Ok(state.recent().items())
}

/// Removes a project from the recent list. The project folder itself is not touched.
#[tauri::command]
pub async fn project_forget(state: State<'_, AppState>, path: String) -> Result<(), IpcError> {
    state.recent().forget(&path).map_err(Error::from)?;
    Ok(())
}

/// Where the New Project dialog suggests saving: `Documents\PixAlbum`, or `<home>\PixAlbum` when
/// Documents is synced by OneDrive or similar (sync clients can corrupt an open database).
#[tauri::command]
pub async fn project_default_parent(app: AppHandle) -> Result<String, IpcError> {
    Ok(default_parent(&app)?.to_string_lossy().into_owned())
}

/// The folder projects go in by default: `Documents\PixAlbum`, or `<home>\PixAlbum` when
/// Documents is cloud-synced.
pub(crate) fn default_parent(app: &AppHandle) -> Result<PathBuf, Error> {
    let paths = app.path();
    let docs = paths.document_dir().ok().filter(|d| !looks_cloud_synced(d));
    let base = match docs {
        Some(docs) => docs,
        None => paths.home_dir().map_err(Error::internal)?,
    };
    Ok(base.join(APP_TITLE))
}

pub(crate) fn activate(
    app: &AppHandle,
    state: &AppState,
    project: Project,
) -> Result<ProjectInfo, Error> {
    let info = project.info()?;
    if let Err(err) = state.recent().touch(project.name(), project.root()) {
        // The project is open either way; a stale recent list is not worth failing over.
        tracing::warn!(%err, "could not update the recent-projects list");
    }
    set_title(app, Some(&info.name));
    state.jobs().cancel_all();
    // A shared proof belongs to the project being replaced.
    crate::commands::share::stop_share(app);
    // The open album belongs to the project being replaced.
    close_album(state);
    let previews = state.previews();
    previews.set_project(Some((info.path.clone(), project.catalog_path())));
    let analysis = state.analysis();
    analysis.set_project(Some((info.path.clone(), project.catalog_path())));
    *state.project() = Some(project);
    // Undo belongs to the project it was made in.
    state.marks().clear();
    // Picks up previews left unfinished last time, for example when the app closed mid-way.
    previews.ensure();
    analysis.ensure();
    Ok(info)
}

fn set_title(app: &AppHandle, project: Option<&str>) {
    let title = match project {
        Some(name) => format!("{name} - {APP_TITLE}"),
        None => APP_TITLE.to_string(),
    };
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.set_title(&title);
    }
}
