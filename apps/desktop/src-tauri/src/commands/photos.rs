//! Browsing the open project: the filtered, sorted photo list, one photo's details, and finding
//! photos from a pasted list of file names. Reads use the project's own catalog connection;
//! imports write through another one (WAL), so a list is never held up by an import.

use album_catalog::{
    NameMatch, PhotoColumns, PhotoInfo, PhotoSort, add_keyword, count_matching, list_photos,
    match_names, photo_info,
};
use album_core::{Error, IpcError};
use tauri::{AppHandle, State};
use tauri_specta::Event;

use crate::events::LibraryChangedEvent;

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

/// How many photos match each filter, in order: the Cull page's bucket counts in one call.
#[tauri::command]
pub async fn photos_count(
    state: State<'_, AppState>,
    filters: Vec<String>,
) -> Result<Vec<u32>, IpcError> {
    let guard = state.project();
    let project = guard.as_ref().ok_or_else(no_project)?;
    let conn = project.catalog().conn();
    let counts = filters
        .iter()
        .map(|f| count_matching(conn, f))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Error::from)?;
    Ok(counts)
}

/// What the loupe shows about one photo.
#[tauri::command]
pub async fn photo_details(state: State<'_, AppState>, id: u32) -> Result<PhotoInfo, IpcError> {
    let guard = state.project();
    let project = guard.as_ref().ok_or_else(no_project)?;
    let info = photo_info(project.catalog().conn(), id).map_err(Error::from)?;
    Ok(info.ok_or_else(|| Error::NotFound(format!("Photo {id} is not in this project.")))?)
}

/// The photos named in `text`: file names a client picked, pasted from anywhere (see
/// `album_catalog::match_names`).
#[tauri::command]
pub async fn photos_match_names(
    state: State<'_, AppState>,
    text: String,
) -> Result<NameMatch, IpcError> {
    let guard = state.project();
    let project = guard.as_ref().ok_or_else(no_project)?;
    Ok(match_names(project.catalog().conn(), &text).map_err(Error::from)?)
}

/// Adds a keyword to photos and returns how many did not have it yet.
#[tauri::command]
pub async fn photos_add_keyword(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<u32>,
    keyword: String,
) -> Result<u32, IpcError> {
    let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
    let mut guard = state.project();
    let project = guard.as_mut().ok_or_else(no_project)?;
    let added =
        add_keyword(project.catalog_mut().conn_mut(), &ids, &keyword).map_err(Error::from)?;
    // A keyword filter may now list other photos.
    let event = LibraryChangedEvent {
        project: project.root().to_string_lossy().into_owned(),
        photo_count: project.catalog().photo_count().map_err(Error::from)?,
    };
    drop(guard);
    if let Err(err) = event.emit(&app) {
        tracing::warn!(%err, "could not tell the UI about a new keyword");
    }
    Ok(added)
}
