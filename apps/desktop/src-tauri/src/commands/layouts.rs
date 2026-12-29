//! Layout suggestions for the open album's spreads: ranked layouts for a spread's photos, one
//! applied as a single undoable edit, a spread saved as a layout, a saved one removed.

use album_catalog::Catalog;
use album_core::{Error, IpcError};
use album_doc::{Background, Element, FrameMask, Rect, now_ms};
use album_library::{
    MAX_BLANK, Suggestion, album_designs, apply_layout, spread_layout, suggest_layouts,
};
use serde::Serialize;
use specta::Type;
use tauri::State;

use crate::commands::albums::{AlbumView, changed, with_album};
use crate::state::{AppState, OpenAlbum};

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LayoutSuggestions {
    pub spread: u32,
    /// Best first.
    pub items: Vec<LayoutItem>,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LayoutItem {
    pub id: String,
    /// One the user saved.
    pub saved: bool,
    /// Out of 100.
    pub score: u32,
    /// What costs it most, in words ("crops 14 % of the photos").
    pub reason: Option<String>,
    pub frames: Vec<LayoutFrame>,
    /// An album design's page colour.
    pub page: Option<Background>,
    /// Its blocks, lines and sample words, bottom first.
    pub decor: Vec<LayoutDecor>,
}

/// Something an album design places among its photos.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LayoutDecor {
    /// How many of the frames lie under it.
    pub over: u32,
    pub element: Element,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LayoutFrame {
    pub rect: Rect,
    pub photo: Option<u32>,
    /// Where the photo lands, as fractions of the frame: x, y, width, height.
    pub image: [f64; 4],
    /// How an album design shows the photo; None for plain.
    pub shown: Option<LayoutShown>,
}

/// A photo's look in an album design.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LayoutShown {
    pub opacity: f64,
    pub mono: bool,
    /// The width of its white edge; 0 for none.
    pub edge_mm: f64,
    pub radius_mm: f64,
    /// Each corner's own radius (top left, top right, bottom right, bottom left).
    pub corners_mm: Option<[f64; 4]>,
    pub mask: Option<FrameMask>,
}

impl LayoutSuggestions {
    fn new(spread: u32, items: Vec<Suggestion>) -> Self {
        let items = items
            .into_iter()
            .map(|s| LayoutItem {
                id: s.id,
                saved: s.saved,
                score: s.score.clamp(0.0, 100.0).round() as u32,
                reason: s.reason,
                frames: s
                    .frames
                    .into_iter()
                    .map(|f| LayoutFrame {
                        rect: f.rect,
                        photo: f.photo,
                        image: f.image,
                        shown: f.shown.map(|s| LayoutShown {
                            opacity: s.opacity,
                            mono: s.mono,
                            edge_mm: s.edge_mm,
                            radius_mm: s.radius_mm,
                            corners_mm: s.corners_mm,
                            mask: s.mask,
                        }),
                    })
                    .collect(),
                page: s.page,
                decor: s
                    .decor
                    .into_iter()
                    .map(|(over, element)| LayoutDecor { over, element })
                    .collect(),
            })
            .collect();
        Self { spread, items }
    }
}

fn check_count(count: Option<u32>) -> Result<(), Error> {
    match count {
        Some(n) if n == 0 || n > MAX_BLANK => Err(Error::InvalidInput(format!(
            "Lay out 1 to {MAX_BLANK} frames."
        ))),
        _ => Ok(()),
    }
}

/// Runs `f` with the open album and the project's catalog, locking `project` before `album` as
/// `AppState` asks.
pub(crate) fn with_catalog<T>(
    state: &AppState,
    f: impl FnOnce(&mut OpenAlbum, &Catalog) -> Result<T, Error>,
) -> Result<T, Error> {
    let guard = state.project();
    let project = guard
        .as_ref()
        .ok_or_else(|| Error::Conflict("Open a project to lay out spreads.".into()))?;
    with_album(state, |open| f(open, project.catalog()))
}

/// Layouts for the spread's unlocked photo frames, or for `count` empty frames when it has none.
#[tauri::command]
pub async fn layout_suggest(
    state: State<'_, AppState>,
    spread: u32,
    count: Option<u32>,
) -> Result<LayoutSuggestions, IpcError> {
    check_count(count)?;
    let saved = state.layouts().list();
    let items = with_catalog(&state, |open, catalog| {
        Ok(suggest_layouts(
            catalog,
            open.session.album(),
            spread,
            &saved,
            count,
        )?)
    })?;
    Ok(LayoutSuggestions::new(spread, items))
}

/// The album designs with room for the spread's photos: the closest count first. `look` shows
/// them in their look, else their photo places only.
#[tauri::command]
pub async fn layout_designs(
    state: State<'_, AppState>,
    spread: u32,
    look: bool,
) -> Result<LayoutSuggestions, IpcError> {
    let items = with_catalog(&state, |open, catalog| {
        let colors = look.then(|| state.colors().as_ref());
        Ok(album_designs(
            catalog,
            open.session.album(),
            spread,
            colors,
        )?)
    })?;
    Ok(LayoutSuggestions::new(spread, items))
}

/// Lays the spread out with `layout`, as one step to undo; `look` gives an album design its look.
#[tauri::command]
pub async fn layout_apply(
    state: State<'_, AppState>,
    spread: u32,
    layout: String,
    count: Option<u32>,
    look: bool,
) -> Result<AlbumView, IpcError> {
    check_count(count)?;
    let saved = state.layouts().list();
    Ok(with_catalog(&state, |open, catalog| {
        let edit = apply_layout(
            catalog,
            open.session.album(),
            spread,
            &layout,
            &saved,
            count,
            look.then(|| state.colors().as_ref()),
        )?;
        let message = open.session.edit(&[edit], None, now_ms())?;
        Ok(changed(&state, open, message))
    })?)
}

/// Keeps the spread's photo frames as a layout of the user's own. Returns what to tell them.
#[tauri::command]
pub async fn layout_save(state: State<'_, AppState>, spread: u32) -> Result<String, IpcError> {
    let spec = with_album(&state, |open| {
        Ok(spread_layout(open.session.album(), spread)?)
    })?;
    let n = spec.free.as_ref().map_or(0, Vec::len);
    state.layouts().save(spec).map_err(Error::from)?;
    let photos = if n == 1 {
        "1 photo".into()
    } else {
        format!("{n} photos")
    };
    Ok(format!(
        "Saved the layout. It is offered for spreads of {photos}."
    ))
}

#[tauri::command]
pub async fn layout_remove(state: State<'_, AppState>, id: String) -> Result<(), IpcError> {
    state.layouts().remove(&id).map_err(Error::from)?;
    Ok(())
}
