use std::sync::atomic::{AtomicUsize, Ordering};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::json;
use tower::ServiceExt;

use super::*;
use crate::flipbook::{COMMENTS_VERSION, FlipbookData, FlipbookPage, page as flipbook_page};
use crate::round::{ProofBook, ProofPage, ProofRound};

const TOKEN: &str = "0123456789abcdef0123456789abcdef";
const JPEG: &[u8] = b"\xFF\xD8\xFF not really a jpeg";

/// A project at `dir` with one proof of album "a1": spread 4, its page and image on disk.
fn project(dir: &std::path::Path) -> Share {
    let folder = dir.join("exports").join("A proof 1");
    std::fs::create_dir_all(folder.join("spreads")).unwrap();
    std::fs::write(folder.join("spreads").join("01.jpg"), JPEG).unwrap();
    std::fs::write(folder.join("secret.txt"), "not for the client").unwrap();
    let data = FlipbookData {
        proof: "p1".into(),
        album: "a1".into(),
        album_name: "A".into(),
        studio: None,
        round: 1,
        at_ms: 0.0,
        comments_version: COMMENTS_VERSION,
        previous: None,
        share: false,
        pages: vec![FlipbookPage {
            spread: Some(4),
            label: "Spread 1".into(),
            file: "spreads/01.jpg".into(),
            width: 1600,
            height: 800,
            since: None,
        }],
    };
    std::fs::write(folder.join("index.html"), flipbook_page(&data)).unwrap();
    let book = ProofBook {
        rounds: vec![ProofRound {
            n: 1,
            id: "p1".into(),
            at_ms: 0.0,
            version: String::new(),
            folder: folder.to_string_lossy().into_owned(),
            zip: String::new(),
            pages: vec![ProofPage {
                spread: Some(4),
                hash: "h".into(),
            }],
        }],
        feedback: Vec::new(),
    };
    save_book(dir, "a1", &book).unwrap();
    Share {
        root: dir.to_path_buf(),
        album: "a1".into(),
        token: TOKEN.into(),
    }
}

fn app(share: &Share, calls: &Arc<AtomicUsize>) -> Router {
    let calls = Arc::clone(calls);
    router(
        share.clone(),
        Arc::new(move |_: &Imported| {
            calls.fetch_add(1, Ordering::SeqCst);
        }),
    )
}

async fn send(app: Router, request: Request<Body>) -> (StatusCode, axum::http::HeaderMap, Vec<u8>) {
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let body = to_bytes(response.into_body(), 1 << 24).await.unwrap();
    (status, headers, body.to_vec())
}

fn get(path: &str) -> Request<Body> {
    Request::get(path).body(Body::empty()).unwrap()
}

fn post(body: impl Into<Body>) -> Request<Body> {
    Request::post(format!("/{TOKEN}/comments"))
        .header("content-type", "application/json")
        .body(body.into())
        .unwrap()
}

fn comments_file() -> String {
    json!({
        "pixalbumComments": 1, "proof": "p1", "album": "a1", "client": "Asha",
        "savedAt": "2026-12-29T10:00:00Z", "albumVerdict": "approved",
        "spreads": [{ "spread": 4, "verdict": "approved",
            "comments": [{ "id": "c1", "text": "Lovely", "pin": [0.5, 0.5], "at": "x" }] }]
    })
    .to_string()
}

#[tokio::test]
async fn the_page_is_the_proof_in_share_mode() {
    let dir = tempfile::tempdir().unwrap();
    let share = project(dir.path());
    let calls = Arc::new(AtomicUsize::new(0));

    let (status, headers, _) = send(app(&share, &calls), get(&format!("/{TOKEN}"))).await;
    assert_eq!(status, StatusCode::TEMPORARY_REDIRECT);
    assert_eq!(headers[header::LOCATION], format!("/{TOKEN}/").as_str());

    let (status, headers, body) = send(app(&share, &calls), get(&format!("/{TOKEN}/"))).await;
    assert_eq!(status, StatusCode::OK);
    let html = String::from_utf8(body).unwrap();
    assert!(html.contains(r#""share":true"#) && html.contains("connect-src 'self'"));
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(headers[header::REFERRER_POLICY], "no-referrer");
}

#[tokio::test]
async fn only_the_right_token_and_the_named_images_answer() {
    let dir = tempfile::tempdir().unwrap();
    let share = project(dir.path());
    let calls = Arc::new(AtomicUsize::new(0));
    let wrong = "fedcba9876543210fedcba9876543210";
    for path in [
        format!("/{wrong}/"),
        format!("/{wrong}/spreads/01.jpg"),
        format!("/{TOKEN}/spreads/02.jpg"),
        format!("/{TOKEN}/spreads/..%2Fsecret.txt"),
        format!("/{TOKEN}/secret.txt"),
        format!("/{TOKEN}/index.html"),
        "/".to_owned(),
    ] {
        let (status, _, _) = send(app(&share, &calls), get(&path)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
    }
    let (status, headers, body) = send(
        app(&share, &calls),
        get(&format!("/{TOKEN}/spreads/01.jpg")),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CONTENT_TYPE], "image/jpeg");
    assert_eq!(body, JPEG);
    let (status, _, _) = send(app(&share, &calls), {
        let mut r = post(comments_file());
        *r.uri_mut() = format!("/{wrong}/comments").parse().unwrap();
        r
    })
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn sent_comments_are_imported_once() {
    let dir = tempfile::tempdir().unwrap();
    let share = project(dir.path());
    let calls = Arc::new(AtomicUsize::new(0));

    let (status, _, body) = send(app(&share, &calls), post(comments_file())).await;
    assert_eq!(status, StatusCode::OK, "{}", String::from_utf8_lossy(&body));
    let reply: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(reply["summary"].as_str().unwrap().contains("Asha"));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let book = load_book(dir.path(), "a1");
    assert_eq!(book.feedback.len(), 1);
    assert_eq!(book.feedback[0].client, "Asha");

    let (status, _, body) = send(app(&share, &calls), post(comments_file())).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(String::from_utf8_lossy(&body).contains("already imported"));
    let (status, _, _) = send(app(&share, &calls), post("not json")).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _, _) = send(app(&share, &calls), post(vec![b' '; MAX_FILE + 1])).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_proof_whose_folder_is_gone_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let share = project(dir.path());
    std::fs::remove_dir_all(dir.path().join("exports")).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let (status, _, body) = send(app(&share, &calls), get(&format!("/{TOKEN}/"))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(String::from_utf8_lossy(&body).contains("no longer on the studio's computer"));
}

#[tokio::test]
async fn it_listens_and_stops() {
    let dir = tempfile::tempdir().unwrap();
    let share = project(dir.path());
    let running = start(
        share,
        (Ipv4Addr::LOCALHOST, 0).into(),
        Arc::new(|_: &Imported| {}),
    )
    .await
    .unwrap();
    let addr = running.addr();
    assert!(tokio::net::TcpStream::connect(addr).await.is_ok());
    running.stop().await;
    assert!(tokio::net::TcpStream::connect(addr).await.is_err());
    assert_eq!(token().len(), 32);
    assert_ne!(token(), token());
}
