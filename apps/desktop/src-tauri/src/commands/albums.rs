//! Albums of the open project: list, create, open, edit with undo and redo, delete. A change
//! returns at once with the new album; the saver writes it in the background and
//! `AlbumSavedEvent` tells the UI when it is on disk.

use album_catalog::fingerprints;
use album_core::{Error, IpcError};
use album_doc::{Album, AlbumStore, AlbumSummary, CoverBox, Edit, NewAlbum, Preset, now_ms};
use serde::Serialize;
use specta::Type;
use tauri::State;

use crate::state::{AppState, OpenAlbum};

/// The open album and what Undo and Redo would do next.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AlbumView {
    pub album: Album,
    pub undo: Option<String>,
    pub redo: Option<String>,
    /// Every change is on disk.
    pub saved: bool,
    /// What the call just did: "Added 2 spreads", "Undone: Added 2 spreads". `None` when it
    /// changed nothing.
    pub message: Option<String>,
    /// Something the user should know about the album, such as a recovery from a version.
    pub notice: Option<String>,
    /// The cover's sheet and parts, when the album has a cover.
    pub cover: Option<CoverView>,
}

/// What the editor needs to draw the cover: the cover view's preset (trim = the visible cover,
/// bleed = the wrap), where the parts are, and the spine the paper gives.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CoverView {
    pub preset: Preset,
    pub parts: CoverBox,
    pub estimate_mm: f64,
}

fn cover_view(album: &Album) -> Option<CoverView> {
    let view = album.cover_view()?;
    let cover = album.cover.as_ref()?;
    Some(CoverView {
        preset: view.preset,
        parts: album.cover_box()?,
        estimate_mm: cover.spec.estimate(album.spreads.len()),
    })
}

/// Gives the open album a cover: its background, and its name on the front and the spine in
/// the style's title font. One undo step.
#[tauri::command]
pub async fn album_add_cover(state: State<'_, AppState>) -> Result<AlbumView, IpcError> {
    Ok(with_album(&state, |open| {
        let edit = album_library::new_cover(open.session.album());
        let message = open.session.edit(&[edit], None, now_ms())?;
        Ok(changed(&state, open, message))
    })?)
}

/// The project's albums, last changed first.
#[tauri::command]
pub async fn albums_list(state: State<'_, AppState>) -> Result<Vec<AlbumSummary>, IpcError> {
    let store = project_store(&state, "see its albums")?;
    Ok(store.list().map_err(Error::from)?)
}

/// Creates an album in the open project and opens it.
#[tauri::command]
pub async fn album_create(
    state: State<'_, AppState>,
    spec: NewAlbum,
) -> Result<AlbumView, IpcError> {
    let store = project_store(&state, "make an album")?;
    close_album(&state);
    let session = store.create(spec, now_ms()).map_err(Error::from)?;
    tracing::info!(album = %session.album().id, "album created");
    let open = OpenAlbum { store, session };
    let view = view(&open, None, None);
    *state.album() = Some(open);
    Ok(view)
}

/// Opens an album; the open one, if any, is saved and closed first.
#[tauri::command]
pub async fn album_open(state: State<'_, AppState>, id: String) -> Result<AlbumView, IpcError> {
    let store = project_store(&state, "open an album")?;
    close_album(&state);
    let opened = store.open(&id, now_ms()).map_err(Error::from)?;
    if let Some(notice) = &opened.notice {
        tracing::warn!(album = %id, notice, "album recovered");
    }
    let open = OpenAlbum {
        store,
        session: opened.session,
    };
    let view = view(&open, None, opened.notice);
    *state.album() = Some(open);
    Ok(view)
}

/// The open album, or `null` when none is open.
#[tauri::command]
pub async fn album_current(state: State<'_, AppState>) -> Result<Option<AlbumView>, IpcError> {
    Ok(state.album().as_ref().map(|open| view(open, None, None)))
}

/// Saves and closes the open album.
#[tauri::command]
pub async fn album_close(state: State<'_, AppState>) -> Result<(), IpcError> {
    close_album(&state);
    Ok(())
}

/// Applies `edits` as one undoable step, named `label` or after the first edit.
#[tauri::command]
pub async fn album_edit(
    state: State<'_, AppState>,
    mut edits: Vec<Edit>,
    label: Option<String>,
) -> Result<AlbumView, IpcError> {
    fill_fingerprints(&state, &mut edits)?;
    Ok(with_album(&state, |open| {
        let message = open.session.edit(&edits, label, now_ms())?;
        Ok(changed(&state, open, message))
    })?)
}

/// Photos placed from the UI or Claude Code come by id; their fingerprints come from the
/// catalog, so an album still finds its photos if the catalog is rebuilt.
fn fill_fingerprints(state: &AppState, edits: &mut [Edit]) -> Result<(), Error> {
    let refs: Vec<_> = edits
        .iter_mut()
        .flat_map(Edit::photo_refs_mut)
        .filter(|p| p.fp.is_empty())
        .collect();
    if refs.is_empty() {
        return Ok(());
    }
    let ids: Vec<u32> = refs.iter().map(|p| p.id).collect();
    let guard = state.project();
    let project = guard
        .as_ref()
        .ok_or_else(|| Error::Conflict("Open a project to place photos.".into()))?;
    let found = fingerprints(project.catalog().conn(), &ids).map_err(Error::from)?;
    for photo in refs {
        photo.fp = found.get(&photo.id).cloned().ok_or_else(|| {
            Error::NotFound(format!("Photo {} is not in this project.", photo.id))
        })?;
    }
    Ok(())
}

#[tauri::command]
pub async fn album_undo(state: State<'_, AppState>) -> Result<AlbumView, IpcError> {
    Ok(with_album(&state, |open| {
        let done = open.session.undo(now_ms())?;
        Ok(changed(&state, open, done.map(|l| format!("Undone: {l}"))))
    })?)
}

#[tauri::command]
pub async fn album_redo(state: State<'_, AppState>) -> Result<AlbumView, IpcError> {
    Ok(with_album(&state, |open| {
        let done = open.session.redo(now_ms())?;
        Ok(changed(&state, open, done.map(|l| format!("Redone: {l}"))))
    })?)
}

/// Deletes an album. A last version stays in the project, so it can be recovered.
#[tauri::command]
pub async fn album_delete(state: State<'_, AppState>, id: String) -> Result<(), IpcError> {
    let store = project_store(&state, "delete an album")?;
    let is_open = state
        .album()
        .as_ref()
        .is_some_and(|open| open.session.album().id == id);
    if is_open {
        close_album(&state);
    }
    store.delete(&id, now_ms()).map_err(Error::from)?;
    tracing::info!(album = %id, "album deleted");
    Ok(())
}

/// Saves and closes the open album, if any. Called before another album or project opens, and
/// when the project closes.
pub fn close_album(state: &AppState) {
    // Taken out first: the saver's callback locks `album`, so it must be free while flushing.
    let closed = state.album().take();
    if let Some(open) = closed {
        if open.session.is_dirty() {
            let (album, history) = open.session.to_save();
            state.saver().queue(&open.store, album, history);
        }
        state.saver().flush();
        tracing::info!(album = %open.session.album().id, "album closed");
    }
}

/// The albums of the open project.
pub(crate) fn project_store(state: &AppState, action: &str) -> Result<AlbumStore, Error> {
    let guard = state.project();
    let project = guard
        .as_ref()
        .ok_or_else(|| Error::Conflict(format!("Open a project to {action}.")))?;
    Ok(AlbumStore::new(project.root()))
}

/// Runs `f` on the open album.
pub(crate) fn with_album<T>(
    state: &AppState,
    f: impl FnOnce(&mut OpenAlbum) -> Result<T, Error>,
) -> Result<T, Error> {
    let mut guard = state.album();
    let open = guard
        .as_mut()
        .ok_or_else(|| Error::Conflict("Open an album first.".into()))?;
    f(open)
}

/// The view after a call; queues a save when it changed something.
pub(crate) fn changed(state: &AppState, open: &OpenAlbum, message: Option<String>) -> AlbumView {
    if message.is_some() {
        let (album, history) = open.session.to_save();
        state.saver().queue(&open.store, album, history);
    }
    view(open, message, None)
}

pub(crate) fn view(open: &OpenAlbum, message: Option<String>, notice: Option<String>) -> AlbumView {
    let session = &open.session;
    AlbumView {
        cover: cover_view(session.album()),
        album: session.album().clone(),
        undo: session.undo_label().map(str::to_owned),
        redo: session.redo_label().map(str::to_owned),
        saved: !session.is_dirty(),
        message,
        notice,
    }
}
