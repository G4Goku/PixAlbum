//! The client's comments on a proof (Step 11.2): importing a comments file into the album's
//! proof book, listing the comments with the spread they are on now, the photo under each pin
//! and whether the spread changed since the proof, and marking them done.

use std::path::Path;

use album_core::{Error, IpcError};
use album_doc::{Album, Element};
use album_mcp::Note;
use album_proof::feedback::{MAX_FILE, import, set_done};
use album_proof::{Imported, ProofBook, ProofError, Verdict, load_book, save_book, spread_hash};
use serde::Serialize;
use specta::Type;
use tauri::State;

use crate::commands::export::{album_now, project_of};
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CommentsView {
    pub files: Vec<ClientFileView>,
    pub comments: Vec<CommentView>,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ClientFileView {
    pub round: u32,
    pub client: String,
    pub saved_at: String,
    pub comments: u32,
    pub open: u32,
    pub album_approved: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CommentView {
    /// `<proof id>/<comment id>`.
    pub key: String,
    pub round: u32,
    pub client: String,
    /// The spread it is on, the cover's included; 0 when that spread is no longer in the album.
    pub spread: u32,
    pub text: String,
    /// Fractions of the trimmed page.
    pub pin: Option<[f64; 2]>,
    pub at: String,
    pub done: bool,
    /// The spread changed since the proof the client saw.
    pub changed: bool,
    /// The photo under the pin now.
    pub photo: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ImportedView {
    pub round: u32,
    pub client: String,
    pub comments: u32,
    pub new_comments: u32,
    pub approved: u32,
    pub changes: u32,
    pub album_approved: bool,
    /// One line saying all of it.
    pub summary: String,
}

/// The album's imported comments.
#[tauri::command]
pub async fn proof_comments(
    state: State<'_, AppState>,
    album: String,
) -> Result<CommentsView, IpcError> {
    let (root, _) = project_of(&state)?;
    let album = album_now(&state, &album)?;
    Ok(views(&album, &load_book(&root, &album.id)))
}

/// Imports a comments file the client saved from a proof.
#[tauri::command]
pub async fn proof_comments_import(
    state: State<'_, AppState>,
    album: String,
    path: String,
) -> Result<ImportedView, IpcError> {
    let got = import_file(&state, &album, Path::new(&path))?;
    Ok(ImportedView {
        round: got.round,
        client: got.client.clone(),
        comments: got.comments as u32,
        new_comments: got.new_comments as u32,
        approved: got.approved as u32,
        changes: got.changes as u32,
        album_approved: got.album_approved,
        summary: got.summary(),
    })
}

/// Marks a comment done, or open again.
#[tauri::command]
pub async fn proof_comment_done(
    state: State<'_, AppState>,
    album: String,
    key: String,
    done: bool,
) -> Result<(), IpcError> {
    let (root, _) = project_of(&state)?;
    let (proof, comment) = key
        .split_once('/')
        .ok_or_else(|| Error::InvalidInput("Not a comment.".into()))?;
    let mut book = load_book(&root, &album);
    if !set_done(&mut book, proof, comment, done) {
        return Err(Error::NotFound("That comment is no longer there.".into()).into());
    }
    save_book(&root, &album, &book).map_err(Error::internal)?;
    Ok(())
}

/// Reads and imports a comments file into the album's proof book.
pub(crate) fn import_file(state: &AppState, album: &str, path: &Path) -> Result<Imported, Error> {
    let (root, _) = project_of(state)?;
    let album = album_now(state, album)?;
    let json = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"));
    let size = std::fs::metadata(path)
        .map_err(|_| Error::NotFound("There is no file there.".into()))?
        .len();
    if !json || size > MAX_FILE as u64 {
        return Err(Error::InvalidInput(
            "Choose the comments file the client saved: a .json file.".into(),
        ));
    }
    let bytes = std::fs::read(path).map_err(Error::internal)?;
    let mut book = load_book(&root, &album.id);
    let got = import(&mut book, &album.id, &bytes, album_doc::now_ms()).map_err(|e| match e {
        ProofError::Comments(why) => Error::InvalidInput(why),
        other => Error::internal(other),
    })?;
    save_book(&root, &album.id, &book).map_err(Error::internal)?;
    tracing::info!(album = %album.id, round = got.round, comments = got.comments, "client comments imported");
    Ok(got)
}

/// The open comments for Claude's `view`: spreads numbered from 1, the cover as 0; comments on
/// spreads no longer in the album are left out.
pub(crate) fn notes(state: &AppState, album: &str) -> Result<Vec<Note>, Error> {
    let (root, _) = project_of(state)?;
    let album = album_now(state, album)?;
    let number = |id: u32| {
        if album.is_cover(id) {
            Some(0)
        } else {
            album
                .spreads
                .iter()
                .position(|s| s.id == id)
                .map(|i| i as u32 + 1)
        }
    };
    let comments = views(&album, &load_book(&root, &album.id)).comments;
    Ok(comments
        .into_iter()
        .filter(|c| !c.done && c.spread != 0)
        .filter_map(|c| {
            Some(Note {
                spread: number(c.spread)?,
                photo: c.photo,
                text: c.text,
                changed: c.changed,
            })
        })
        .collect())
}

/// Every imported comment, as the album stands now.
pub(crate) fn views(album: &Album, book: &ProofBook) -> CommentsView {
    let cover = album.cover.as_ref().map(|c| c.spread.id);
    let mut files = Vec::new();
    let mut comments = Vec::new();
    for file in &book.feedback {
        let round = book.rounds.iter().find(|r| r.id == file.proof);
        let mut count = 0;
        let mut open = 0;
        for page in &file.pages {
            let id = match page.spread {
                Some(id) => album.spreads.iter().any(|s| s.id == id).then_some(id),
                None => cover,
            };
            let now = id.and_then(|id| album.spread_by_id(id));
            let then = round.and_then(|r| r.pages.iter().find(|p| p.spread == page.spread));
            let changed = match (now, then) {
                (Some(s), Some(p)) => spread_hash(s) != p.hash,
                _ => false,
            };
            for c in &page.comments {
                count += 1;
                open += u32::from(!c.done);
                comments.push(CommentView {
                    key: format!("{}/{}", file.proof, c.id),
                    round: file.round,
                    client: file.client.clone(),
                    spread: id.unwrap_or(0),
                    text: c.text.clone(),
                    pin: c.pin,
                    at: c.at.clone(),
                    done: c.done,
                    changed,
                    photo: match (id, c.pin) {
                        (Some(id), Some(pin)) => pin_photo(album, id, pin),
                        _ => None,
                    },
                });
            }
        }
        files.push(ClientFileView {
            round: file.round,
            client: file.client.clone(),
            saved_at: file.saved_at.clone(),
            comments: count,
            open,
            album_approved: file.album_verdict == Some(Verdict::Approved),
        });
    }
    CommentsView { files, comments }
}

/// The topmost photo under a pin on spread `id` (the cover's included): the pin is a fraction
/// of the trimmed page, frames are in millimetres from the trim's corner.
pub(crate) fn pin_photo(album: &Album, id: u32, pin: [f64; 2]) -> Option<u32> {
    let shown;
    let (spread, trim) = if album.is_cover(id) {
        shown = album.cover_view()?;
        (shown.spreads.first()?, shown.preset.spread())
    } else {
        (
            album.spreads.iter().find(|s| s.id == id)?,
            album.preset.spread(),
        )
    };
    let (x, y) = (pin[0] * trim.w, pin[1] * trim.h);
    // The topmost frame under it decides, an empty one too; hidden ones do not print.
    let frame = spread.elements.iter().rev().find_map(|e| match e {
        Element::Photo(f) if !f.hidden && inside(&f.rect, f.rotation, x, y) => Some(f),
        _ => None,
    })?;
    frame.photo.as_ref().map(|p| p.id)
}

/// Whether (x, y) is in the rect turned `deg` degrees about its centre, as the editor tests.
fn inside(r: &album_doc::Rect, deg: f64, x: f64, y: f64) -> bool {
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let (sin, cos) = (-deg).to_radians().sin_cos();
    let (dx, dy) = (x - cx, y - cy);
    let lx = dx * cos - dy * sin;
    let ly = dx * sin + dy * cos;
    lx.abs() <= r.w / 2.0 && ly.abs() <= r.h / 2.0
}

#[cfg(test)]
#[path = "client_comments_tests.rs"]
mod tests;
