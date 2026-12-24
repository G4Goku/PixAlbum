//! What Claude's `build`, `edit` and `view` tools ask of the app: an album as it is, a new
//! album, and changes to one. Changes go through the open album's session, so they join its
//! undo history and are saved like the user's own; an album Claude changes is opened first
//! (the open one is saved and closed), and `AlbumChangedEvent` shows each change at once.

use album_core::{Error, IpcError};
use album_doc::{Album, NewAlbum, Preset, now_ms};
use album_mcp::{Changed, Work};
use tauri::AppHandle;
use tauri_specta::Event;

use crate::commands::albums::{AlbumView, changed, close_album, project_store, view};
use crate::events::AlbumChangedEvent;
use crate::state::{AppState, OpenAlbum};

/// The album as it is now: live when open, else as saved.
pub fn album(state: &AppState, id: &str) -> Result<Album, String> {
    if let Some(open) = state.album().as_ref()
        && open.session.album().id == id
    {
        return Ok(open.session.album().clone());
    }
    let store = project_store(state, "see its albums").map_err(text)?;
    store.read_saved(id).map_err(|e| text(e.into()))
}

pub fn presets(state: &AppState) -> Vec<Preset> {
    state.presets().all()
}

/// Makes an album and opens it, as the New album wizard does.
pub fn create(app: &AppHandle, state: &AppState, spec: NewAlbum) -> Result<String, String> {
    let store = project_store(state, "make an album").map_err(text)?;
    close_album(state);
    let session = store.create(spec, now_ms()).map_err(|e| text(e.into()))?;
    let id = session.album().id.clone();
    tracing::info!(album = %id, "album created by Claude");
    let open = OpenAlbum { store, session };
    let shown = view(&open, None, None);
    *state.album() = Some(open);
    tell(app, state, shown, true);
    Ok(id)
}

/// Works out a change on the album (opened first if need be) and applies it as one step.
pub fn change(
    app: &AppHandle,
    state: &AppState,
    id: &str,
    work: &mut Work<'_>,
) -> Result<Changed, String> {
    let opened = open(state, id)?;
    let saved = state.layouts().list();
    // Project before album, as every command takes them.
    let project = state.project();
    let catalog = project
        .as_ref()
        .ok_or("No project open: open one in PixAlbum first.")?
        .catalog();
    let mut guard = state.album();
    let open = guard
        .as_mut()
        .filter(|o| o.session.album().id == id)
        .ok_or("Another album was opened in the app meanwhile: try again.")?;
    let change = work(open.session.album(), catalog, &saved)?;
    let message = open
        .session
        .edit(&change.edits, Some(change.label), now_ms())
        .map_err(|e| text(e.into()))?;
    let shown = changed(state, open, message.clone());
    drop(guard);
    drop(project);
    if let Some(m) = &message {
        tracing::info!(album = id, change = %m, "album changed by Claude");
    }
    let album = shown.album.clone();
    if message.is_some() || opened {
        tell(app, state, shown, opened);
    }
    Ok(Changed {
        album,
        message,
        opened,
    })
}

/// Undoes or redoes the album's last step, made by Claude or in the app.
pub fn undo(app: &AppHandle, state: &AppState, id: &str, redo: bool) -> Result<Changed, String> {
    let opened = open(state, id)?;
    let mut guard = state.album();
    let open = guard
        .as_mut()
        .filter(|o| o.session.album().id == id)
        .ok_or("Another album was opened in the app meanwhile: try again.")?;
    let done = if redo {
        open.session.redo(now_ms())
    } else {
        open.session.undo(now_ms())
    }
    .map_err(|e| text(e.into()))?;
    let word = if redo { "Redone" } else { "Undone" };
    let message = done.map(|l| format!("{word}: {l}"));
    let shown = changed(state, open, message.clone());
    drop(guard);
    let album = shown.album.clone();
    tell(app, state, shown, opened);
    Ok(Changed {
        album,
        message,
        opened,
    })
}

/// Opens the album unless it is the open one; true when it had to.
fn open(state: &AppState, id: &str) -> Result<bool, String> {
    let is_open = state
        .album()
        .as_ref()
        .is_some_and(|o| o.session.album().id == id);
    if is_open {
        return Ok(false);
    }
    let store = project_store(state, "open an album").map_err(text)?;
    close_album(state);
    let opened = store.open(id, now_ms()).map_err(|e| text(e.into()))?;
    tracing::info!(album = id, "album opened by Claude");
    *state.album() = Some(OpenAlbum {
        store,
        session: opened.session,
    });
    Ok(true)
}

/// Shows the change in the UI.
fn tell(app: &AppHandle, state: &AppState, view: AlbumView, opened: bool) {
    let project = state
        .project()
        .as_ref()
        .map(|p| p.root().to_string_lossy().into_owned())
        .unwrap_or_default();
    let event = AlbumChangedEvent {
        project,
        view,
        opened,
    };
    if let Err(err) = event.emit(app) {
        tracing::warn!(%err, "could not tell the UI about Claude's album change");
    }
}

fn text(err: Error) -> String {
    IpcError::from(err).message
}
