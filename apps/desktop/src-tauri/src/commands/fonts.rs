//! The user's own fonts: added from `.ttf` and `.otf` files to the app's `fonts/` folder, for
//! every project. A project keeps copies of those its albums use (the album saver makes them).

use std::path::Path;

use album_core::{Error, IpcError};
use album_doc::{Album, CustomFonts, FontEntry, add_font, remove_font};
use album_render::{Fonts, font_opens};
use serde::Serialize;
use specta::Type;
use tauri::State;

use crate::commands::looks::root_of;
use crate::state::AppState;

/// What adding font files did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FontsAdded {
    /// Families added or given another style, in the order of the files.
    pub families: Vec<String>,
    /// Those that are variable fonts: only their default weight is drawn.
    pub variable: Vec<String>,
    /// Files left out, each with why: "Old.ttc: it is a font collection…".
    pub refused: Vec<String>,
}

/// The fonts text can use now: the bundled ones, the user's, and the open project's copies.
pub(crate) fn fonts_of(state: &AppState) -> CustomFonts {
    let project = state.project().as_ref().map(|p| p.root().to_path_buf());
    CustomFonts::load(project.as_deref(), state.own_fonts_dir())
}

/// The fonts to draw `album` with, read from the bundled ones' `dir` and the user's.
pub(crate) fn drawing_fonts(
    state: &AppState,
    dir: &Path,
    album: &Album,
) -> Result<Fonts, album_render::RenderError> {
    Fonts::load_with(dir, &fonts_of(state).for_album(album))
}

/// The user's own fonts, by name.
#[tauri::command]
pub async fn fonts_list(state: State<'_, AppState>) -> Result<Vec<FontEntry>, IpcError> {
    Ok(fonts_of(&state).entries())
}

/// Adds the font files at `paths` (chosen in the file dialog); those that cannot be used are
/// named with the reason, and the others still added.
#[tauri::command]
pub async fn fonts_add(
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<FontsAdded, IpcError> {
    let mut out = FontsAdded {
        families: Vec::new(),
        variable: Vec::new(),
        refused: Vec::new(),
    };
    for path in &paths {
        let path = Path::new(path);
        match add_font(state.own_fonts_dir(), path, font_opens) {
            Ok(font) => {
                if font.variable && !out.variable.contains(&font.family) {
                    out.variable.push(font.family.clone());
                }
                if !out.families.contains(&font.family) {
                    out.families.push(font.family);
                }
            }
            Err(err) => {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                out.refused.push(format!("{name}: {err}"));
            }
        }
    }
    tracing::info!(
        added = out.families.len(),
        refused = out.refused.len(),
        "fonts added"
    );
    Ok(out)
}

/// Takes an own font out of the app's list. Returns the open project's albums that use it: they
/// keep their copy, so nothing in them changes.
#[tauri::command]
pub async fn font_remove(
    state: State<'_, AppState>,
    family: String,
) -> Result<Vec<String>, IpcError> {
    let root = root_of(&state, "").ok();
    let open = state.album().as_ref().map(|o| o.session.album().clone());
    let uses = remove_font(
        state.own_fonts_dir(),
        root.as_deref(),
        &family,
        open.as_ref(),
    )
    .map_err(Error::from)?;
    tracing::info!(albums = uses.len(), "font removed");
    Ok(uses)
}
