//! Browsing the open project: the filtered, sorted photo list and one photo's details. Both read
//! the project's own catalog connection; imports write through another one (WAL), so a list is
//! never held up by an import.

use album_catalog::{PhotoColumns, PhotoInfo, PhotoSort, list_photos, photo_info};
use album_core::{Error, IpcError};
use tauri::State;

use crate::state::AppState;

fn no_project() -> Error {
    Error::Conflict("Open a project to see its photos.".into())
}

/// The photos matching `filter` (the filter language shared with MCP, e.g. `rating>=3 pick`),
/// as parallel columns. An empty filter lists every photo.
#[tauri::command]
pub async fn photos_list(
    state: State<'_, AppState>,
    filter: String,
    sort: PhotoSort,
    descending: bool,
) -> Result<PhotoColumns, IpcError> {
    let guard = state.project();
    let project = guard.as_ref().ok_or_else(no_project)?;
    let list =
        list_photos(project.catalog().conn(), &filter, sort, descending).map_err(Error::from)?;
    Ok(list)
}

/// What the loupe shows about one photo.
#[tauri::command]
pub async fn photo_details(state: State<'_, AppState>, id: u32) -> Result<PhotoInfo, IpcError> {
    let guard = state.project();
    let project = guard.as_ref().ok_or_else(no_project)?;
    let info = photo_info(project.catalog().conn(), id).map_err(Error::from)?;
    Ok(info.ok_or_else(|| Error::NotFound(format!("Photo {id} is not in this project.")))?)
}
