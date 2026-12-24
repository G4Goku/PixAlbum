//! The `pxa` protocol serves cached images of the open project's photos to the UI:
//! `/t/<id>` grid thumbnail, `/p/<id>` loupe preview, `/e/<id>` thumbnail embedded in the photo.
//! While a thumbnail or preview is still being made, a smaller image stands in for it, marked
//! uncacheable so the UI gets the real one when it asks again. Only cache files are served.
//! A thumbnail or preview that was made but has since been deleted from the cache is made again.

use std::fs;

use album_catalog::{PREVIEW_READY, preview_key, set_preview_state};
use album_library::{CachedImage, cache_path};
use tauri::http::{Request, Response, StatusCode, header};
use tauri::{AppHandle, Manager};
use tauri_specta::Event;

use crate::events::LibraryChangedEvent;

use crate::state::AppState;

pub const SCHEME: &str = "pxa";

/// The image a URL asks for, and the stand-ins to try while it is not made yet.
fn wanted(kind: &str) -> Option<&'static [CachedImage]> {
    use CachedImage::{Embedded, Preview, Thumb};
    match kind {
        "t" => Some(&[Thumb, Embedded]),
        "p" => Some(&[Preview, Thumb, Embedded]),
        "e" => Some(&[Embedded]),
        _ => None,
    }
}

/// `/t/42` → `("t", 42)`.
fn parse(path: &str) -> Option<(&str, i64)> {
    let mut parts = path.trim_start_matches('/').split('/');
    let (kind, id) = (parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    Some((kind, id.parse().ok().filter(|id| *id > 0)?))
}

pub fn respond(app: &AppHandle, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let Some((kind, id)) = parse(request.uri().path()) else {
        return status(StatusCode::BAD_REQUEST);
    };
    let Some(images) = wanted(kind) else {
        return status(StatusCode::BAD_REQUEST);
    };
    let state = app.state::<AppState>();
    let key = {
        let project = state.project();
        project
            .as_ref()
            .and_then(|p| preview_key(p.catalog().conn(), id).ok().flatten())
    };
    let Some((fp, made)) = key else {
        return status(StatusCode::NOT_FOUND);
    };
    for (i, image) in images.iter().enumerate() {
        let bytes = fs::read(cache_path(state.cache_dir(), &fp, *image));
        if bytes.is_err() && i == 0 && should_exist(kind, made) {
            make_again(app, &state, &[id]);
        }
        if let Ok(bytes) = bytes {
            // A photo's images never change (the cache is keyed by its content), so the one
            // asked for can be cached for good; a stand-in must not be.
            let cache = if i == 0 {
                "max-age=31536000, immutable"
            } else {
                "no-store"
            };
            return Response::builder()
                .header(header::CONTENT_TYPE, "image/jpeg")
                .header(header::CACHE_CONTROL, cache)
                .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
                .body(bytes)
                .unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR));
        }
    }
    status(StatusCode::NOT_FOUND)
}

/// Whether the image `kind` asks for was made, going by the photo's preview state.
fn should_exist(kind: &str, state: u8) -> bool {
    match kind {
        "t" => state >= 2,
        "p" => state >= PREVIEW_READY,
        _ => false,
    }
}

/// The cache file was deleted (by hand, or by a disk clean-up): queue the photos again and tell
/// the UI, which lists again and so asks for the images once they are remade.
pub(crate) fn make_again(app: &AppHandle, state: &AppState, ids: &[i64]) {
    let event = {
        let guard = state.project();
        let Some(project) = guard.as_ref() else {
            return;
        };
        let catalog = project.catalog();
        if let Err(err) = set_preview_state(catalog.conn(), ids, 0) {
            tracing::warn!(%err, ?ids, "cannot queue a deleted preview again");
            return;
        }
        LibraryChangedEvent {
            project: project.root().to_string_lossy().into_owned(),
            photo_count: catalog.photo_count().unwrap_or(0),
        }
    };
    tracing::info!(?ids, "cached images were deleted; making them again");
    state.previews().ensure();
    if let Err(err) = event.emit(app) {
        tracing::warn!(%err, "could not tell the UI about a preview to remake");
    }
}

fn status(code: StatusCode) -> Response<Vec<u8>> {
    let mut response = Response::new(Vec::new());
    *response.status_mut() = code;
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("no-store"),
    );
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_image_paths() {
        assert_eq!(parse("/t/42"), Some(("t", 42)));
        assert_eq!(parse("p/7"), Some(("p", 7)));
        assert_eq!(parse("/t/0"), None);
        assert_eq!(parse("/t/-3"), None);
        assert_eq!(parse("/t/42/x"), None);
        assert_eq!(parse("/t/../etc"), None);
        assert_eq!(parse("/t"), None);
        assert!(wanted("x").is_none());
        assert_eq!(wanted("p").map(<[_]>::len), Some(3));
        assert!(should_exist("t", 2) && !should_exist("t", 1));
        assert!(should_exist("p", 3) && !should_exist("p", 2));
        assert!(!should_exist("e", 3));
    }
}
