//! "Copy at another size": an album laid out again on another print preset, added to the
//! project as a new album and opened. The original is not changed.

use std::time::Instant;

use album_core::{Error, IpcError};
use album_doc::{Preset, now_ms};
use album_library::{ReflowSummary, reflow_album};
use tauri::State;

use super::albums::{AlbumView, close_album, project_store, view};
use crate::state::{AppState, OpenAlbum};

/// Copies album `id` at `preset`, named `name` (or "<name>, <size>"), and opens the copy.
#[tauri::command]
pub async fn album_reflow(
    state: State<'_, AppState>,
    id: String,
    preset: Preset,
    name: Option<String>,
) -> Result<AlbumView, IpcError> {
    let start = Instant::now();
    let store = project_store(&state, "copy an album")?;
    // The open album is saved first, so the copy has its latest changes.
    close_album(&state);
    let source = store.read_saved(&id).map_err(Error::from)?;
    let saved = state.layouts().list();
    let (copy, summary) = {
        let guard = state.project();
        let project = guard
            .as_ref()
            .ok_or_else(|| Error::Conflict("Open a project to copy an album.".into()))?;
        reflow_album(project.catalog(), &source, &preset, name.as_deref(), &saved)
            .map_err(Error::from)?
    };
    let session = store.add(copy, now_ms()).map_err(Error::from)?;
    tracing::info!(
        target: "perf",
        from = %id,
        to = %session.album().id,
        spreads = summary.spreads,
        kept = summary.kept,
        changed = summary.changed,
        scaled = summary.scaled,
        total_ms = start.elapsed().as_millis() as u64,
        "album reflow"
    );
    let open = OpenAlbum { store, session };
    let message = message(&preset, &summary);
    let view = view(&open, Some(message), None);
    *state.album() = Some(open);
    Ok(view)
}

/// "Copied at Square 12 × 12: 18 spreads kept their layout, 3 spreads took another."
fn message(preset: &Preset, s: &ReflowSummary) -> String {
    let spreads = |n: usize| {
        if n == 1 {
            "1 spread".to_owned()
        } else {
            format!("{n} spreads")
        }
    };
    let mut parts = Vec::new();
    if s.kept > 0 {
        parts.push(format!("{} kept their layout", spreads(s.kept)));
    }
    if s.changed > 0 {
        parts.push(format!("{} took another", spreads(s.changed)));
    }
    if s.scaled > 0 {
        parts.push(format!("{} scaled to fit", spreads(s.scaled)));
    }
    let mut out = format!("Copied at {}", preset.name);
    if !parts.is_empty() {
        out.push_str(": ");
        out.push_str(&parts.join(", "));
    }
    out.push('.');
    if s.low_ppi > 0 {
        let photos = if s.low_ppi == 1 {
            "1 photo".to_owned()
        } else {
            format!("{} photos", s.low_ppi)
        };
        out.push_str(&format!(" {photos} below the print resolution."));
    }
    out
}

#[cfg(test)]
mod tests {
    use album_doc::builtin_presets;

    use super::*;

    #[test]
    fn the_message_says_what_happened_to_the_spreads() {
        let square = builtin_presets()
            .iter()
            .find(|p| p.id == "square-12")
            .unwrap();
        let s = |kept, changed, scaled, low_ppi| ReflowSummary {
            spreads: kept + changed + scaled + 1,
            kept,
            changed,
            scaled,
            low_ppi,
        };
        let name = &square.name;
        assert_eq!(
            message(square, &s(18, 3, 0, 0)),
            format!("Copied at {name}: 18 spreads kept their layout, 3 spreads took another.")
        );
        assert_eq!(
            message(square, &s(0, 1, 1, 2)),
            format!(
                "Copied at {name}: 1 spread took another, 1 spread scaled to fit. 2 photos below the print resolution."
            )
        );
        assert_eq!(
            message(square, &s(0, 0, 0, 0)),
            format!("Copied at {name}.")
        );
    }
}
