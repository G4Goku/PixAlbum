//! Marking photos: rating, flag and colour label, with undo and redo. Every change is sent to the
//! UI as `MarksChangedEvent`, whoever made it, and written to XMP sidecars when that setting is on.

use std::collections::HashMap;

use album_catalog::{MarkSet, Marks, Project, label_code, photo_paths};
use album_core::{Error, IpcError};
use album_library::{MarkHistory, Marked};
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, State};
use tauri_specta::Event;

use crate::events::{MarkNote, MarksChangedEvent};
use crate::state::AppState;

/// What a mark, undo or redo did, and what Undo and Redo would do next.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MarkOutcome {
    /// How many photos' marks changed.
    pub changed: u32,
    /// "Rated 3 photos 4 stars", "Undone: Picked 1 photo".
    pub message: String,
    pub undo: Option<String>,
    pub redo: Option<String>,
}

/// Who asked for a change to marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The UI, which shows the outcome itself.
    App,
    /// Claude Code, through MCP: the UI hears of it with the change.
    Claude,
}

/// Sets the rating, flag and/or label of the photos in `ids`.
#[tauri::command]
pub async fn photos_mark(
    app: AppHandle,
    state: State<'_, AppState>,
    ids: Vec<u32>,
    set: MarkSet,
) -> Result<MarkOutcome, IpcError> {
    let ids: Vec<i64> = ids.into_iter().map(i64::from).collect();
    Ok(run(&app, &state, Source::App, |history, project| {
        history.mark(project.catalog_mut(), &ids, &set)
    })?)
}

/// Undoes the last change to marks in the open project.
#[tauri::command]
pub async fn marks_undo(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<MarkOutcome, IpcError> {
    Ok(run(&app, &state, Source::App, |history, project| {
        history.undo(project.catalog_mut())
    })?)
}

/// Makes the last undone change again.
#[tauri::command]
pub async fn marks_redo(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<MarkOutcome, IpcError> {
    Ok(run(&app, &state, Source::App, |history, project| {
        history.redo(project.catalog_mut())
    })?)
}

/// Makes a change to marks in the open project: records it for undo, writes sidecars when that
/// setting is on and tells the UI. Used by the commands above and by MCP.
pub(crate) fn run(
    app: &AppHandle,
    state: &AppState,
    source: Source,
    action: impl FnOnce(&mut MarkHistory, &mut Project) -> album_library::Result<Marked>,
) -> Result<MarkOutcome, Error> {
    let mut guard = state.project();
    let project = guard
        .as_mut()
        .ok_or_else(|| Error::Conflict("Open a project to mark its photos.".into()))?;
    let mut history = state.marks();
    let marked = action(&mut history, project)?;
    let outcome = MarkOutcome {
        changed: marked.photos.len() as u32,
        message: marked.message,
        undo: history.undo_label().map(str::to_string),
        redo: history.redo_label().map(str::to_string),
    };
    drop(history);
    if marked.photos.is_empty() {
        return Ok(outcome);
    }

    let event = MarksChangedEvent {
        project: project.root().to_string_lossy().into_owned(),
        ids: marked.photos.iter().map(|(id, _)| *id as u32).collect(),
        rating: marked.photos.iter().map(|(_, m)| m.rating).collect(),
        flag: marked.photos.iter().map(|(_, m)| m.flag).collect(),
        label: marked
            .photos
            .iter()
            .map(|(_, m)| label_code(m.label.as_deref()))
            .collect(),
        note: (source == Source::Claude).then(|| MarkNote {
            message: outcome.message.clone(),
            undo: outcome.undo.clone(),
            redo: outcome.redo.clone(),
        }),
    };
    if state.settings().get().xmp_write_back {
        let ids: Vec<i64> = marked.photos.iter().map(|(id, _)| *id).collect();
        let paths = photo_paths(project.catalog().conn(), &ids).map_err(Error::from)?;
        let marks: HashMap<i64, Marks> = marked.photos.into_iter().collect();
        let jobs = paths
            .into_iter()
            .filter_map(|(id, path)| marks.get(&id).map(|m| (path, m.clone())))
            .collect();
        state.sidecars().write(jobs);
    }
    drop(guard);
    if let Err(err) = event.emit(app) {
        tracing::warn!(%err, "could not tell the UI about changed marks");
    }
    Ok(outcome)
}
