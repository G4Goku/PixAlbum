//! A spread then and now (Step 11.3): as the latest proof that showed it (drawn from the album
//! version saved with that proof) beside the album as it is, both trimmed and unmarked, from the
//! preview cache. The two JPEGs load from `pxa://localhost/compare/<token>`.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};

use album_core::{Error, IpcError};
use album_doc::{Album, AlbumStore};
use album_proof::load_book;
use album_render::{Fonts, WithLooks, encode_jpeg, render_trimmed};
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager};

use crate::commands::export::{album_now, fonts_dir, project_of};
use crate::commands::fonts::drawing_fonts;
use crate::commands::looks::looks_of;
use crate::commands::proof::{MAX_WIDTH, MIN_WIDTH};
use crate::protocol::make_again;
use crate::sheet::previews;
use crate::state::AppState;

const QUALITY: u32 = 88;

/// One pair of JPEGs: its token, then, now.
type Pair = (u32, Vec<u8>, Vec<u8>);

/// The latest pair: `then` at the token, `now` at the token + 1. Older tokens are gone.
#[derive(Default)]
pub struct CompareSlot {
    latest: Mutex<Option<Pair>>,
    next: AtomicU32,
}

impl CompareSlot {
    fn keep(&self, then: Vec<u8>, now: Vec<u8>) -> u32 {
        let token = self.next.fetch_add(2, Ordering::Relaxed) + 1;
        *self.latest.lock().unwrap_or_else(PoisonError::into_inner) = Some((token, then, now));
        token
    }

    pub fn get(&self, token: u32) -> Option<Vec<u8>> {
        let latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        let (base, then, now) = latest.as_ref()?;
        if token == *base {
            Some(then.clone())
        } else if token == base + 1 {
            Some(now.clone())
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CompareView {
    /// The proof compared with.
    pub round: u32,
    pub at_ms: f64,
    /// `pxa://localhost/compare/<then>`, and `<now>`.
    pub then: u32,
    pub now: u32,
    pub width: u32,
    pub height: u32,
}

/// Spread `spread` (the cover's id for the cover) as the latest proof showed it and as it is now,
/// `width` pixels across.
#[tauri::command]
pub async fn proof_compare(
    app: AppHandle,
    album: String,
    spread: u32,
    width: u32,
) -> Result<CompareView, IpcError> {
    tauri::async_runtime::spawn_blocking(move || compare(&app, &album, spread, width))
        .await
        .map_err(|e| Error::Internal(format!("The comparison stopped: {e}")))?
        .map_err(IpcError::from)
}

/// The album of one spread the page is drawn on, and its index there: the cover view for the
/// cover.
fn shown(album: &Album, spread: u32) -> Option<(Album, usize)> {
    if album.is_cover(spread) {
        return album.cover_view().map(|v| (v, 0));
    }
    let index = album.spreads.iter().position(|s| s.id == spread)?;
    Some((album.clone(), index))
}

fn compare(app: &AppHandle, album_id: &str, spread: u32, width: u32) -> Result<CompareView, Error> {
    let state = app.state::<AppState>();
    let (root, _) = project_of(&state)?;
    let now_album = album_now(&state, album_id)?;
    let key = if now_album.is_cover(spread) {
        None
    } else {
        Some(spread)
    };
    let book = load_book(&root, &now_album.id);
    let round = book
        .rounds
        .iter()
        .filter(|r| r.pages.iter().any(|p| p.spread == key))
        .max_by_key(|r| r.n)
        .ok_or_else(|| Error::NotFound("No proof showed this spread yet.".into()))?;
    let gone = || Error::NotFound(format!("The version saved with proof {} is gone.", round.n));
    let then_album = AlbumStore::new(&root)
        .version_album(&now_album.id, &round.version)
        .map_err(|_| gone())?;
    // The cover keeps its id across versions; so do spreads.
    let then = shown(&then_album, spread).ok_or_else(gone)?;
    let now = shown(&now_album, spread)
        .ok_or_else(|| Error::NotFound("The album has no such spread.".into()))?;

    let width = width.clamp(MIN_WIDTH, MAX_WIDTH);
    let fonts_dir = fonts_dir(app)?;
    let looks = looks_of(&state);
    let draw = |(album, index): &(Album, usize)| -> Result<(Vec<u8>, u32, u32), Error> {
        let fonts = drawing_fonts(&state, &fonts_dir, album).unwrap_or_else(|_| Fonts::none());
        let ppm = f64::from(width) / album.preset.spread().w;
        let images = previews(&state, album, &[*index], ppm);
        if !images.missing.is_empty() {
            let ids: Vec<i64> = images.missing.iter().map(|&id| i64::from(id)).collect();
            make_again(app, &state, &ids);
        }
        let with = WithLooks {
            images: &images,
            looks: &looks,
        };
        let image = render_trimmed(album, *index, width, &with, &fonts)
            .map_err(|e| Error::Internal(format!("Could not draw the spread: {e}")))?;
        let jpeg = encode_jpeg(&image, QUALITY)
            .ok_or_else(|| Error::Internal("Could not encode the spread.".into()))?;
        Ok((jpeg, image.width() as u32, image.height() as u32))
    };
    let (then_jpeg, w, h) = draw(&then)?;
    let (now_jpeg, _, _) = draw(&now)?;
    let token = app.state::<CompareSlot>().keep(then_jpeg, now_jpeg);
    Ok(CompareView {
        round: round.n,
        at_ms: round.at_ms,
        then: token,
        now: token + 1,
        width: w,
        height: h,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slot_keeps_the_latest_pair_only() {
        let slot = CompareSlot::default();
        let first = slot.keep(vec![1], vec![2]);
        assert_eq!(slot.get(first), Some(vec![1]));
        assert_eq!(slot.get(first + 1), Some(vec![2]));
        let second = slot.keep(vec![3], vec![4]);
        assert_eq!(second, first + 2);
        assert_eq!(slot.get(first), None);
        assert_eq!(slot.get(second + 1), Some(vec![4]));
        assert_eq!(slot.get(second + 2), None);
    }
}
