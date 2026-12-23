//! Versions of the open album, print sizes and the event and style catalog.

use album_core::{Error, IpcError};
use album_doc::{AlbumCatalog, Preset, VersionInfo, catalog, now_ms};
use tauri::State;

use super::albums::{AlbumView, changed, with_album};
use crate::state::AppState;

/// The longest version name.
const MAX_LABEL: usize = 80;

/// Saved versions of the open album, newest first.
#[tauri::command]
pub async fn album_versions(state: State<'_, AppState>) -> Result<Vec<VersionInfo>, IpcError> {
    Ok(with_album(&state, |open| {
        Ok(open.store.versions(&open.session.album().id)?)
    })?)
}

/// Saves the open album as a named version; returns the versions, newest first.
#[tauri::command]
pub async fn album_version_save(
    state: State<'_, AppState>,
    label: String,
) -> Result<Vec<VersionInfo>, IpcError> {
    if label.trim().chars().count() > MAX_LABEL {
        return Err(Error::InvalidInput(format!(
            "Keep the version name to {MAX_LABEL} characters."
        ))
        .into());
    }
    Ok(with_album(&state, |open| {
        let album = open.session.album();
        open.store.save_version(album, &label, false, now_ms())?;
        Ok(open.store.versions(&album.id)?)
    })?)
}

/// Makes the open album match a version, as one step that Undo takes back.
#[tauri::command]
pub async fn album_version_restore(
    state: State<'_, AppState>,
    file: String,
) -> Result<AlbumView, IpcError> {
    Ok(with_album(&state, |open| {
        let message = open.store.restore(&mut open.session, &file, now_ms())?;
        Ok(changed(&state, open, message))
    })?)
}

/// Built-in print sizes, then the user's own.
#[tauri::command]
pub async fn presets_list(state: State<'_, AppState>) -> Result<Vec<Preset>, IpcError> {
    Ok(state.presets().all())
}

/// Saves a size of the user's own (a new id when it has none of theirs) and returns it.
#[tauri::command]
pub async fn preset_save(state: State<'_, AppState>, preset: Preset) -> Result<Preset, IpcError> {
    Ok(state.presets().save(preset).map_err(Error::from)?)
}

/// Deletes a size of the user's own. Albums keep their copy of it.
#[tauri::command]
pub async fn preset_delete(state: State<'_, AppState>, id: String) -> Result<(), IpcError> {
    state.presets().delete(&id).map_err(Error::from)?;
    Ok(())
}

/// Event types and style families for the New album wizard.
#[tauri::command]
pub async fn album_catalog() -> Result<AlbumCatalog, IpcError> {
    Ok(catalog())
}
