//! The `pxa` protocol serves cached images of the open project's photos to the UI:
//! `/t/<id>` grid thumbnail, `/p/<id>` loupe preview, `/e/<id>` thumbnail embedded in the photo.
//! While a thumbnail or preview is still being made, a smaller image stands in for it, marked
//! uncacheable so the UI gets the real one when it asks again. Only cache files are served.

use std::fs;

use album_catalog::preview_key;
use album_library::{CachedImage, cache_path};
use tauri::http::{Request, Response, StatusCode, header};
use tauri::{AppHandle, Manager};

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
    let fp = {
        let project = state.project();
        project
            .as_ref()
            .and_then(|p| preview_key(p.catalog().conn(), id).ok().flatten())
            .map(|(fp, _)| fp)
    };
    let Some(fp) = fp else {
        return status(StatusCode::NOT_FOUND);
    };
    for (i, image) in images.iter().enumerate() {
        if let Ok(bytes) = fs::read(cache_path(state.cache_dir(), &fp, *image)) {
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
    }
}
