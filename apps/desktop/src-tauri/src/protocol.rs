//! The `pxa` protocol serves cached images of the open project's photos to the UI:
//! `/t/<id>` grid thumbnail, `/p/<id>` loupe preview, `/e/<id>` thumbnail embedded in the photo.
//! While a thumbnail or preview is still being made, a smaller image stands in for it, marked
//! uncacheable so the UI gets the real one when it asks again. Only cache files are served.
//! A thumbnail or preview that was made but has since been deleted from the cache is made again.
//! `/look/<id>` serves the text of one of the project's own looks (`looks/<id>.cube`).

use std::fs;

use album_catalog::{PREVIEW_READY, preview_key, set_preview_state};
use album_library::{CachedImage, cache_path};
use tauri::http::{Request, Response, StatusCode, header};
use tauri::{AppHandle, Manager};
use tauri_specta::Event;

use crate::commands::proof::ProofSlot;
use crate::commands::proof_compare::CompareSlot;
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

/// `/look/night` → `"night"`, for a look id only (so no other file can be named).
fn look_path(path: &str) -> Option<&str> {
    let id = path.trim_start_matches('/').strip_prefix("look/")?;
    album_doc::check_look_id(id).is_ok().then_some(id)
}

/// The text of the open project's look `id`.
fn look(app: &AppHandle, id: &str) -> Response<Vec<u8>> {
    let state = app.state::<AppState>();
    let path = state.project().as_ref().map(|p| {
        p.root()
            .join(album_doc::LOOKS_DIR)
            .join(format!("{id}.cube"))
    });
    match path.and_then(|p| fs::read(p).ok()) {
        Some(bytes) => {
            let mut response = Response::new(bytes);
            let headers = response.headers_mut();
            headers.insert(
                header::CONTENT_TYPE,
                header::HeaderValue::from_static("text/plain; charset=utf-8"),
            );
            headers.insert(
                header::CACHE_CONTROL,
                header::HeaderValue::from_static("no-store"),
            );
            // The editor reads it with fetch from the app's own origin, as it does photos.
            headers.insert(
                header::ACCESS_CONTROL_ALLOW_ORIGIN,
                header::HeaderValue::from_static("*"),
            );
            response
        }
        None => status(StatusCode::NOT_FOUND),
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
    if request
        .uri()
        .path()
        .trim_start_matches('/')
        .starts_with("look/")
    {
        return match look_path(request.uri().path()) {
            Some(id) => look(app, id),
            None => status(StatusCode::BAD_REQUEST),
        };
    }
    let Some((kind, id)) = parse(request.uri().path()) else {
        return status(StatusCode::BAD_REQUEST);
    };
    if kind == "proof" {
        return proof(app, id);
    }
    if kind == "compare" {
        let jpeg = u32::try_from(id)
            .ok()
            .and_then(|t| app.state::<CompareSlot>().get(t));
        return jpeg_or_404(jpeg);
    }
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

/// The editor's latest soft-proof (`/proof/<token>`); an older token is gone. A then-and-now
/// pair (`/compare/<token>`) is served the same way.
fn proof(app: &AppHandle, token: i64) -> Response<Vec<u8>> {
    let jpeg = u32::try_from(token)
        .ok()
        .and_then(|t| app.state::<ProofSlot>().get(t));
    jpeg_or_404(jpeg)
}

/// A JPEG made for this page only, never cached.
fn jpeg_or_404(jpeg: Option<Vec<u8>>) -> Response<Vec<u8>> {
    match jpeg {
        Some(bytes) => Response::builder()
            .header(header::CONTENT_TYPE, "image/jpeg")
            .header(header::CACHE_CONTROL, "no-store")
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .body(bytes)
            .unwrap_or_else(|_| status(StatusCode::INTERNAL_SERVER_ERROR)),
        None => status(StatusCode::NOT_FOUND),
    }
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
        // Soft-proofs: digits only, never a path.
        assert_eq!(parse("/proof/12"), Some(("proof", 12)));
        assert_eq!(parse("/proof/x"), None);
        assert_eq!(parse("/proof/1/../../catalog"), None);
        assert!(wanted("x").is_none());
        assert_eq!(wanted("p").map(<[_]>::len), Some(3));
        assert!(should_exist("t", 2) && !should_exist("t", 1));
        assert!(should_exist("p", 3) && !should_exist("p", 2));
        assert!(!should_exist("e", 3));
    }

    #[test]
    fn look_paths_name_look_ids_only() {
        assert_eq!(look_path("/look/night"), Some("night"));
        assert_eq!(look_path("/look/film-400"), Some("film-400"));
        for bad in [
            "/look/../catalog",
            "/look/a/b",
            "/look/Night",
            "/look/",
            "/look",
            "/t/4",
        ] {
            assert_eq!(look_path(bad), None, "{bad}");
        }
    }
}
