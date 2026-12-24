use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;

use super::*;
use crate::fake::FakeHost;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

fn app() -> Router {
    router(FakeHost::wedding(), TOKEN.into())
}

fn rpc(method: &str, params: Value) -> Request<Body> {
    with(method, params, |r| r)
}

/// A JSON-RPC request with the right token; `edit` changes its headers.
fn with(
    method: &str,
    params: Value,
    edit: impl FnOnce(axum::http::request::Builder) -> axum::http::request::Builder,
) -> Request<Body> {
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
    let builder = Request::post("/mcp")
        .header("host", "127.0.0.1:41234")
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .header("mcp-protocol-version", "2025-06-18")
        .header("authorization", format!("Bearer {TOKEN}"));
    edit(builder).body(Body::from(body.to_string())).unwrap()
}

async fn send(request: Request<Body>) -> (StatusCode, String) {
    let response = app().oneshot(request).await.unwrap();
    let status = response.status();
    let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    (status, String::from_utf8_lossy(&body).into_owned())
}

fn initialize() -> Value {
    json!({
        "protocolVersion": "2025-06-18",
        "capabilities": {},
        "clientInfo": {"name": "test", "version": "1"}
    })
}

#[tokio::test]
async fn refuses_calls_without_the_token() {
    let missing = with("initialize", initialize(), |r| {
        let mut r = r;
        r.headers_mut().unwrap().remove("authorization");
        r
    });
    let (status, body) = send(missing).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(body.contains("wrong or missing token"), "{body}");

    let wrong = with("initialize", initialize(), |r| {
        let mut r = r;
        let bad = "Bearer 0123456789abcdef0123456789abcdee".parse().unwrap();
        r.headers_mut().unwrap().insert("authorization", bad);
        r
    });
    assert_eq!(send(wrong).await.0, StatusCode::UNAUTHORIZED);
    assert!(same(b"abc", b"abc"));
    assert!(!same(b"abc", b"abd"));
    assert!(!same(b"abc", b"abcd"));
}

#[tokio::test]
async fn refuses_browsers_and_other_hosts() {
    let page = with("initialize", initialize(), |r| {
        r.header("origin", "https://example.com")
    });
    let (status, _) = send(page).await;
    assert!(status.is_client_error(), "{status}");

    let rebound = with("initialize", initialize(), |r| {
        let mut r = r;
        r.headers_mut()
            .unwrap()
            .insert("host", "pixalbum.example.com".parse().unwrap());
        r
    });
    let (status, _) = send(rebound).await;
    assert!(status.is_client_error(), "{status}");
}

#[tokio::test]
async fn answers_initialize_and_tool_calls() {
    let (status, body) = send(rpc("initialize", initialize())).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let reply: Value = serde_json::from_str(&body).unwrap();
    let result = &reply["result"];
    assert_eq!(result["serverInfo"]["name"], "pixalbum");
    let instructions = result["instructions"].as_str().unwrap();
    assert!(instructions.contains(album_catalog::FILTER_HELP));
    assert!(instructions.contains("Prompts: design_album (from a brief) and review_album."));
    assert!(result["capabilities"]["prompts"].is_object(), "{body}");

    // Stateless: a call needs no session from an earlier initialize.
    let call = rpc(
        "tools/call",
        json!({"name": "photos", "arguments": {"where": "flag:pick", "fields": "id,name"}}),
    );
    let (status, body) = send(call).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let reply: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        reply["result"]["content"][0]["text"],
        "id|name\np0002|DSC_0002.jpg\n1-1 of 1"
    );

    let error = rpc(
        "tools/call",
        json!({"name": "photos", "arguments": {"where": "rating>>1"}}),
    );
    let (_, body) = send(error).await;
    let reply: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(reply["result"]["isError"], true, "{body}");
}

#[tokio::test]
async fn serves_the_lean_tool_list() {
    let (status, body) = send(rpc("tools/list", json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let reply: Value = serde_json::from_str(&body).unwrap();
    let tools = serde_json::to_string(&reply["result"]["tools"]).unwrap();
    assert!(
        !tools.contains("$schema") && !tools.contains("\"null\""),
        "{tools}"
    );
    // What Claude Code reads with every request: about 4 characters a token.
    assert!(tools.len() / 4 <= 1_150, "{} tokens", tools.len() / 4);
}

#[tokio::test]
async fn serves_the_prompts() {
    let (status, body) = send(rpc("prompts/list", json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let reply: Value = serde_json::from_str(&body).unwrap();
    let names: Vec<&str> = reply["result"]["prompts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["design_album", "review_album"]);

    let get = rpc(
        "prompts/get",
        json!({"name": "design_album", "arguments": {"brief": "Family first"}}),
    );
    let (_, body) = send(get).await;
    let reply: Value = serde_json::from_str(&body).unwrap();
    let text = reply["result"]["messages"][0]["content"]["text"].as_str();
    assert!(
        text.is_some_and(|t| t.starts_with("Design a PixAlbum album from this brief: Family first")),
        "{body}"
    );
    let missing = rpc(
        "prompts/get",
        json!({"name": "design_album", "arguments": {}}),
    );
    let (_, body) = send(missing).await;
    assert!(body.contains("design_album needs a brief."), "{body}");
}

#[tokio::test]
async fn serves_the_help_resources() {
    let (status, body) = send(rpc("resources/list", json!({}))).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let reply: Value = serde_json::from_str(&body).unwrap();
    let uris: Vec<&str> = reply["result"]["resources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["uri"].as_str().unwrap())
        .collect();
    assert_eq!(uris, ["pixalbum://help/ops", "pixalbum://help/filter"]);

    let read = rpc("resources/read", json!({"uri": "pixalbum://help/ops"}));
    let (_, body) = send(read).await;
    let reply: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(
        reply["result"]["contents"][0]["text"],
        album_library::OPS_HELP,
        "{body}"
    );
    let missing = rpc("resources/read", json!({"uri": "pixalbum://nope"}));
    let (_, body) = send(missing).await;
    assert!(body.contains("No resource pixalbum://nope"), "{body}");
}

#[tokio::test]
async fn starts_on_a_free_port_and_stops() {
    let host = FakeHost::empty();
    let short = start(host.clone(), 0, "short".into()).await;
    assert!(short.is_err(), "a short token is refused");
    let running = start(host.clone(), 0, TOKEN.into()).await.unwrap();
    let port = running.port();
    assert_ne!(port, 0);
    // The same port again is taken, so another one is chosen.
    let second = start(host, port, TOKEN.into()).await.unwrap();
    assert_ne!(second.port(), port);
    second.stop().await;
    running.stop().await;
}
