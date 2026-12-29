//! A project's own looks: `.cube` files imported into its bundle, listed beside the built-ins
//! (the editor's Look chips) and removed once no photo uses them.

use std::path::{Path, PathBuf};

use album_core::{Error, IpcError};
use album_doc::{LookEntry, Looks};
use album_library::{import_look, project_looks, remove_look};
use tauri::State;

use crate::state::AppState;

/// The open project's bundle folder.
pub(crate) fn root_of(state: &AppState, doing: &str) -> Result<PathBuf, Error> {
    let guard = state.project();
    let project = guard
        .as_ref()
        .ok_or_else(|| Error::Conflict(format!("Open a project to {doing}.")))?;
    Ok(project.root().to_path_buf())
}

/// The looks photos can take now: the built-ins and the open project's own.
pub(crate) fn looks_of(state: &AppState) -> Looks {
    match state.project().as_ref() {
        Some(project) => project_looks(project.root()),
        None => Looks::builtin(),
    }
}

/// Every look: the built-ins, then the project's by name.
#[tauri::command]
pub async fn looks_list(state: State<'_, AppState>) -> Result<Vec<LookEntry>, IpcError> {
    Ok(looks_of(&state).entries())
}

/// Copies the `.cube` file at `path` (chosen in the file dialog) into the project.
#[tauri::command]
pub async fn look_import(state: State<'_, AppState>, path: String) -> Result<LookEntry, IpcError> {
    let root = root_of(&state, "import a look")?;
    let entry = import_look(&root, Path::new(&path)).map_err(Error::from)?;
    tracing::info!(id = %entry.id, "look imported");
    Ok(entry)
}

/// Removes project look `id`, unless photos use it (the open album with its latest edits).
#[tauri::command]
pub async fn look_remove(state: State<'_, AppState>, id: String) -> Result<(), IpcError> {
    let root = root_of(&state, "remove a look")?;
    let open = state.album().as_ref().map(|o| o.session.album().clone());
    remove_look(&root, &id, open.as_ref()).map_err(Error::from)?;
    tracing::info!(%id, "look removed");
    Ok(())
}
