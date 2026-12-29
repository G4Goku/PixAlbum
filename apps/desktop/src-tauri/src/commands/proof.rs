//! Soft-proofing in the editor: the open spread drawn by the export's renderer from the preview
//! cache, proofed through the album's export profile (`album_export::proof`), kept as one JPEG
//! that the page loads from `pxa://localhost/proof/<token>`.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};

use album_core::{Error, IpcError};
use album_export::ColorProfile;
use album_export::profiles::Intent;
use album_export::proof::{Proof, Proofer};
use album_export::settings::load_settings;
use album_render::{Fonts, WithLooks, encode_jpeg, image_from_rgba, render_spread, rgba_pixels};
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager};

use crate::commands::export::{fonts_dir, project_of};
use crate::commands::fonts::drawing_fonts;
use crate::commands::looks::looks_of;
use crate::protocol::make_again;
use crate::sheet::previews;
use crate::state::AppState;

/// Widths the page may ask for, in pixels.
pub const MIN_WIDTH: u32 = 256;
pub const MAX_WIDTH: u32 = 3000;
const QUALITY: u32 = 90;

/// The latest proof, by its token. Only one is kept: the editor shows one spread. The proofing
/// transforms are kept too while the profile, intent and paper setting stay the same.
#[derive(Default)]
pub struct ProofSlot {
    latest: Mutex<Option<(u32, Vec<u8>)>>,
    next: AtomicU32,
    proofer: Mutex<Option<(ProoferKey, Proofer)>>,
}

type ProoferKey = (Vec<u8>, Intent, bool);

impl ProofSlot {
    fn proof(
        &self,
        rgba: &[u8],
        profile: &ColorProfile,
        intent: Intent,
        paper: bool,
        marks: bool,
    ) -> Result<Proof, album_export::Error> {
        let key = (profile.icc().to_vec(), intent, paper);
        let mut kept = self.proofer.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.as_ref().is_none_or(|(k, _)| *k != key) {
            *kept = Some((key, Proofer::new(profile, intent, paper)?));
        }
        let (_, proofer) = kept.as_ref().expect("made above");
        proofer.proof(rgba, marks)
    }

    fn keep(&self, jpeg: Vec<u8>) -> u32 {
        let token = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        *self.latest.lock().unwrap_or_else(PoisonError::into_inner) = Some((token, jpeg));
        token
    }

    /// The proof with this token, while it is the latest.
    pub fn get(&self, token: u32) -> Option<Vec<u8>> {
        let latest = self.latest.lock().unwrap_or_else(PoisonError::into_inner);
        latest
            .as_ref()
            .filter(|(t, _)| *t == token)
            .map(|(_, jpeg)| jpeg.clone())
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProofView {
    /// Load it from `pxa://localhost/proof/<token>`.
    pub token: u32,
    pub width: u32,
    pub height: u32,
    /// The share of the spread the profile cannot print as shown, 0 to 1.
    pub out_of_gamut: f64,
    /// The profile's name.
    pub profile: String,
    /// One of PixAlbum's own spaces (sRGB, Adobe RGB, P3), not a lab's file.
    pub builtin: bool,
}

/// The open spread (or the cover) as the album's export profile prints it, `width` pixels
/// wide with its bleed. With `paper` the paper's white shows; with `marks` colours the profile
/// cannot print are painted over.
#[tauri::command]
pub async fn spread_proof(
    app: AppHandle,
    spread: u32,
    width: u32,
    paper: bool,
    marks: bool,
) -> Result<ProofView, IpcError> {
    tauri::async_runtime::spawn_blocking(move || proof(&app, spread, width, paper, marks))
        .await
        .map_err(|e| Error::Internal(format!("The proof stopped: {e}")))?
        .map_err(IpcError::from)
}

fn proof(
    app: &AppHandle,
    spread: u32,
    width: u32,
    paper: bool,
    marks: bool,
) -> Result<ProofView, Error> {
    let started = std::time::Instant::now();
    let state = app.state::<AppState>();
    let (root, _) = project_of(&state)?;
    let album = state
        .album()
        .as_ref()
        .map(|open| open.session.album().clone())
        .ok_or_else(|| Error::Conflict("Open an album to proof it.".into()))?;
    let settings = load_settings(&root, &album);
    let (shown, index) = if album.is_cover(spread) {
        (
            album
                .cover_view()
                .ok_or_else(|| Error::NotFound("The album has no cover.".into()))?,
            0,
        )
    } else {
        let index = album
            .spread_index(spread)
            .ok_or_else(|| Error::NotFound(format!("The album has no spread {spread}.")))?;
        (album, index)
    };
    let width = clamp_width(width);
    let ppm = f64::from(width) / shown.preset.spread_with_bleed().w;

    let images = previews(&state, &shown, &[index], ppm);
    if !images.missing.is_empty() {
        let ids: Vec<i64> = images.missing.iter().map(|&id| i64::from(id)).collect();
        make_again(app, &state, &ids);
    }
    let looks = looks_of(&state);
    let fonts = fonts_dir(app)
        .ok()
        .and_then(|dir| drawing_fonts(&state, &dir, &shown).ok())
        .unwrap_or_else(Fonts::none);
    let with = WithLooks {
        images: &images,
        looks: &looks,
    };
    let drawn = render_spread(&shown, index, ppm as f32, &with, &fonts)
        .map_err(|e| Error::Internal(format!("Could not draw the spread: {e}")))?;
    let rgba =
        rgba_pixels(&drawn).ok_or_else(|| Error::Internal("Could not read the spread.".into()))?;
    let draw_ms = started.elapsed().as_millis() as u64;

    let profile = settings
        .output_profile()
        .map_err(|e| Error::InvalidInput(format!("The export profile cannot be read: {e}")))?;
    let proofed = app
        .state::<ProofSlot>()
        .proof(&rgba, &profile, settings.intent, paper, marks)
        .map_err(|e| Error::InvalidInput(e.to_string()))?;
    let (w, h) = (drawn.width(), drawn.height());
    let image = image_from_rgba(w, h, proofed.rgba)
        .ok_or_else(|| Error::Internal("Could not make the proof.".into()))?;
    let jpeg = encode_jpeg(&image, QUALITY)
        .ok_or_else(|| Error::Internal("Could not encode the proof.".into()))?;
    let token = app.state::<ProofSlot>().keep(jpeg);
    tracing::info!(
        width = w,
        ms = started.elapsed().as_millis() as u64,
        out = proofed.out_of_gamut,
        draw_ms,
        "proof drawn"
    );
    Ok(ProofView {
        token,
        width: w as u32,
        height: h as u32,
        out_of_gamut: proofed.out_of_gamut,
        profile: profile.description().to_owned(),
        builtin: profile.builtin().is_some(),
    })
}

/// A width the page may ask for.
fn clamp_width(width: u32) -> u32 {
    width.clamp(MIN_WIDTH, MAX_WIDTH)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_are_kept_in_range() {
        assert_eq!(clamp_width(0), MIN_WIDTH);
        assert_eq!(clamp_width(1800), 1800);
        assert_eq!(clamp_width(100_000), MAX_WIDTH);
    }

    #[test]
    fn only_the_latest_proof_is_served() {
        let slot = ProofSlot::default();
        let first = slot.keep(vec![1]);
        assert_eq!(slot.get(first), Some(vec![1]));
        let second = slot.keep(vec![2]);
        assert_eq!(slot.get(first), None);
        assert_eq!(slot.get(second), Some(vec![2]));
        assert_eq!(slot.get(0), None);
    }
}
