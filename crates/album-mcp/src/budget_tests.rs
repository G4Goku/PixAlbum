//! Token budgets, measured over the real JSON-RPC endpoint on a 400-photo fake wedding: the
//! size of every tool's reply, resource and prompt, and a replay of the Step 9 brief ("Design a
//! 30-spread album for this wedding, royal style, focus on family") as `design_album` lays it
//! out. Text counts as characters / 4; an image at the 1.15 MP ceiling a sheet may reach
//! (width × height / 750), whatever the fake host reports.

use std::sync::Arc;

use album_doc::Element;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use serde_json::{Value, json};
use tower::ServiceExt;

use crate::fake::FakeHost;
use crate::host::{ClientNotes, Finding, Host, Note, PageMark};
use crate::server::router;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";
/// The most a contact sheet can cost: 1.15 MP at width × height / 750.
const IMAGE: usize = 1_150_000 / 750;

fn tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

/// Sends JSON-RPC calls to a fresh router over one host, counting what comes back.
struct Session {
    host: Arc<FakeHost>,
    calls: usize,
    tokens: usize,
    log: Vec<(String, usize)>,
}

impl Session {
    fn new(host: Arc<FakeHost>) -> Self {
        Self {
            host,
            calls: 0,
            tokens: 0,
            log: Vec::new(),
        }
    }

    async fn rpc(&self, method: &str, params: Value) -> Value {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        let request = Request::post("/mcp")
            .header("host", "127.0.0.1:41234")
            .header("content-type", "application/json")
            .header("accept", "application/json, text/event-stream")
            .header("mcp-protocol-version", "2025-06-18")
            .header("authorization", format!("Bearer {TOKEN}"))
            .body(Body::from(body.to_string()))
            .unwrap();
        let app = router(self.host.clone(), TOKEN.into());
        let response = app.oneshot(request).await.unwrap();
        let bytes = to_bytes(response.into_body(), 1 << 22).await.unwrap();
        let reply: Value = serde_json::from_slice(&bytes).unwrap();
        reply["result"].clone()
    }

    /// Counts something PixAlbum puts in the session that is not a tool call.
    fn note(&mut self, what: &str, size: usize) {
        self.tokens += size;
        self.log.push((what.into(), size));
    }

    /// Calls a tool; returns its text and what the reply costs.
    async fn call(&mut self, name: &str, args: Value) -> (String, usize) {
        let result = self
            .rpc("tools/call", json!({"name": name, "arguments": args}))
            .await;
        assert_ne!(result["isError"], true, "{name} {args}: {result}");
        let mut text = String::new();
        let mut size = 0;
        for block in result["content"].as_array().unwrap() {
            match block["type"].as_str() {
                Some("image") => size += IMAGE,
                _ => {
                    let t = block["text"].as_str().unwrap_or_default();
                    size += tokens(t);
                    text.push_str(t);
                }
            }
        }
        self.calls += 1;
        self.note(&format!("{name} {args}"), size);
        (text, size)
    }

    fn report(&self) -> String {
        let lines: Vec<String> = self
            .log
            .iter()
            .map(|(what, size)| format!("{size:>6}  {}", what.chars().take(90).collect::<String>()))
            .collect();
        format!(
            "{}\n{} calls, {} tokens",
            lines.join("\n"),
            self.calls,
            self.tokens
        )
    }
}

/// The photos on spread `n` (from 1) of the album built last.
fn photos_on(host: &FakeHost, n: usize) -> Vec<u32> {
    let id = host.albums().unwrap()[0].id.clone();
    let album = host.album(&id).unwrap();
    album.spreads[n - 1]
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::Photo(f) => f.photo.as_ref().map(|p| p.id),
            _ => None,
        })
        .collect()
}

fn p(id: u32) -> String {
    format!("p{id:04}")
}

#[tokio::test]
async fn the_scripted_brief_fits_in_15_calls_and_12k_tokens() {
    let mut s = Session::new(FakeHost::shoot(400));
    let init = s
        .rpc(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "replay", "version": "1"}}),
        )
        .await;
    s.note(
        "instructions",
        tokens(init["instructions"].as_str().unwrap()),
    );
    let tools = s.rpc("tools/list", json!({})).await;
    s.note("tool definitions", tokens(&tools["tools"].to_string()));
    let prompt = s
        .rpc(
            "prompts/get",
            json!({"name": "design_album", "arguments": {
                "brief": "Design a 30-spread album for this wedding, royal style, focus on family"
            }}),
        )
        .await;
    let text = prompt["messages"][0]["content"]["text"].as_str().unwrap();
    s.note("design_album prompt", tokens(text));

    s.call("status", json!({})).await;
    s.call(
        "photos",
        json!({"where": "keyword:family", "fields": "id,rating,flag", "limit": 10}),
    )
    .await;
    let (outline, _) = s
        .call(
            "build",
            json!({"new": "Anu & Rahul", "preset": "sheet-12x36", "style": "royal-heritage",
                   "event": "wedding-kerala", "spreads": 30,
                   "photos": "keyword:family or flag:pick or rating>=4"}),
        )
        .await;
    assert!(outline.contains("30 spreads"), "{outline}");
    s.call("view", json!({"mode": "overview"})).await;
    s.call("view", json!({"mode": "overview", "spreads": "25-30"}))
        .await;
    s.call("view", json!({"mode": "sheet", "spreads": "5-7"}))
        .await;
    s.call("view", json!({"mode": "layouts", "spreads": "8"}))
        .await;

    // As Claude would from the overview: a spread with a few photos, and a fuller one later.
    let (a, five) = (3..=30)
        .map(|n| (n, photos_on(&s.host, n)))
        .find(|(_, ids)| ids.len() >= 2)
        .unwrap();
    let (b, twelve) = (a + 4..=30)
        .map(|n| (n, photos_on(&s.host, n)))
        .find(|(_, ids)| ids.len() >= 4)
        .unwrap();
    s.call(
        "edit",
        json!({"ops": [
            format!("hero s{a} {}", p(five[0])),
            "layout s8 next".to_owned(),
            "frames s* border 0.5 #C9A227 shadow soft".to_owned(),
            "text s1 font=\"Great Vibes\" size=60 color=#C9A227".to_owned(),
            "background s6 #3B0F1A".to_owned(),
            format!("crop {} 1.2 0.5 0.4", p(five[1])),
        ]}),
    )
    .await;
    s.call(
        "edit",
        json!({"ops": [
            format!("photos s{b} {} {} {}", p(twelve[0]), p(twelve[1]), p(twelve[2])),
            format!("text s{b} add \"Family\" at=bottom on=photos font=\"Great Vibes\" size=36"),
        ]}),
    )
    .await;
    *s.host.findings.lock().unwrap() = (1..=3)
        .map(|k| Finding {
            error: false,
            spread: Some(k * 4),
            photo: Some(i64::from(k) * 10),
            problem: "190 ppi < 300 dpi".into(),
        })
        .collect();
    s.call("deliver", json!({})).await;

    let report = s.report();
    println!("{report}");
    assert!(s.calls <= 15, "{report}");
    assert!(s.tokens <= 12_000, "{report}");
}

/// The `pixalbum` skill's files, as Claude reads them.
fn skill(files: &[&str]) -> usize {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/pixalbum");
    files
        .iter()
        .map(|f| tokens(&std::fs::read_to_string(root.join(f)).unwrap()))
        .sum()
}

/// The skill's cull (Step 9B): 90 picks of a 400-photo shoot, seven sheets and six close looks.
#[tokio::test]
async fn the_skills_cull_fits_in_25k_tokens() {
    let mut s = Session::new(FakeHost::shoot(400));
    let read = skill(&["SKILL.md", "cull.md", "events/hindu-wedding.md"]);
    s.note("skill", read);
    s.call("status", json!({})).await;
    for first in (1..=225).step_by(36) {
        let spreads = format!("{first}-{}", (first + 35).min(225));
        s.call(
            "view",
            json!({"where": "shortlist:225", "spreads": spreads}),
        )
        .await;
    }
    for i in 0..6 {
        let filter = format!("id:p{},p{}", 10 + i * 20, 12 + i * 20);
        s.call("view", json!({"where": filter})).await;
    }
    s.call(
        "photos",
        json!({"where": "flag:pick or rating>=1", "fields": "id,flag,rating", "limit": 200}),
    )
    .await;
    let ids: Vec<String> = (1..=90).map(|i| p(i * 4)).collect();
    s.call("mark", json!({"ids": ids, "flag": "pick"})).await;
    let report = s.report();
    println!("{report}");
    assert!(s.tokens <= 25_000, "{report}");
}

/// The skill's design: 15 leaves, one round over eight weak ones, and the look afterwards.
#[tokio::test]
async fn the_skills_design_fits_in_15k_tokens() {
    let mut s = Session::new(FakeHost::shoot(400));
    let read = skill(&[
        "SKILL.md",
        "design.md",
        "patterns.md",
        "events/hindu-wedding.md",
    ]);
    s.note("skill", read);
    s.call("status", json!({})).await;
    s.call(
        "build",
        json!({"new": "Anu & Rahul", "preset": "sheet-12x36", "style": "editorial",
               "event": "wedding-kerala", "spreads": 15, "title": "", "photos": "not_rejected"}),
    )
    .await;
    s.call("view", json!({"mode": "overview"})).await;
    s.call("view", json!({"mode": "check"})).await;
    s.call("edit", json!({"ops": ["photos s4 p40 p41 p42"]}))
        .await;
    s.call("view", json!({"mode": "designs", "spreads": "2-9"}))
        .await;
    s.call("edit", json!({"ops": ["layout s4 best"]})).await;
    for spreads in ["2-4", "5-7", "8-9"] {
        s.call("view", json!({"mode": "sheet", "spreads": spreads}))
            .await;
    }
    s.call("edit", json!({"ops": ["crop p40 1 0.5 0.3"]})).await;
    s.call("view", json!({"mode": "overview"})).await;
    s.call("deliver", json!({})).await;
    let report = s.report();
    println!("{report}");
    assert!(s.calls <= 15, "{report}");
    assert!(s.tokens <= 15_000, "{report}");
}

/// A client's answers to proof 2 of a 30-spread album.
fn client_answers() -> ClientNotes {
    let marks = [
        PageMark::Approved,
        PageMark::Approved,
        PageMark::Changes,
        PageMark::Approved,
        PageMark::Changed,
        PageMark::Waiting,
    ];
    ClientNotes {
        proof: 2,
        pages: (0..=30)
            .map(|n| (n, marks[n as usize % marks.len()]))
            .collect(),
        album: Some((1, true)),
        notes: (0..5)
            .map(|i| Note {
                spread: 3 + i * 6,
                photo: Some(40 + i),
                text: "Could this photo be a little brighter, and the frame beside it smaller?"
                    .into(),
                changed: i % 2 == 0,
            })
            .collect(),
    }
}

/// Each reply's ceiling, as the table in `docs/architecture/mcp-design.md` lists it.
#[tokio::test]
async fn every_reply_stays_within_its_budget() {
    let mut s = Session::new(FakeHost::shoot(400));
    let init = s
        .rpc(
            "initialize",
            json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "sizes", "version": "1"}}),
        )
        .await;
    let mut sizes: Vec<(&str, usize, usize)> = Vec::new();
    sizes.push((
        "instructions",
        tokens(init["instructions"].as_str().unwrap()),
        250,
    ));
    let tools = s.rpc("tools/list", json!({})).await;
    sizes.push((
        "tool definitions",
        tokens(&tools["tools"].to_string()),
        1_150,
    ));
    for (uri, most) in [
        ("pixalbum://help/ops", 450),
        ("pixalbum://help/filter", 150),
    ] {
        let read = s.rpc("resources/read", json!({"uri": uri})).await;
        let text = read["contents"][0]["text"].as_str().unwrap();
        sizes.push((uri, tokens(text), most));
    }
    for (name, args) in [
        (
            "design_album",
            json!({"brief": "A 30-spread wedding album, royal style, focus on family"}),
        ),
        ("review_album", json!({})),
    ] {
        let got = s
            .rpc("prompts/get", json!({"name": name, "arguments": args}))
            .await;
        let text = got["messages"][0]["content"]["text"].as_str().unwrap();
        sizes.push((name, tokens(text), 400));
    }
    let calls: Vec<(&str, &str, Value, usize)> = vec![
        ("status", "status", json!({}), 60),
        ("photos (50 rows)", "photos", json!({}), 800),
        (
            "photos (10 rows, 3 fields)",
            "photos",
            json!({"where": "keyword:family", "fields": "id,rating,flag", "limit": 10}),
            80,
        ),
        (
            "mark",
            "mark",
            json!({"ids": ["p0002", "p0003"], "rating": 4}),
            40,
        ),
        (
            "build (30 spreads)",
            "build",
            json!({"new": "Anu & Rahul", "preset": "sheet-12x36", "style": "royal-heritage", "spreads": 30, "photos": "not_rejected"}),
            500,
        ),
        ("view outline (30 spreads)", "view", json!({}), 500),
        (
            "view layouts",
            "view",
            json!({"mode": "layouts", "spreads": "4"}),
            250,
        ),
        (
            "view designs",
            "view",
            json!({"mode": "designs", "spreads": "4"}),
            250,
        ),
        (
            "view designs (10 spreads)",
            "view",
            json!({"mode": "designs", "spreads": "4-13"}),
            650,
        ),
        ("view check", "view", json!({"mode": "check"}), 400),
        (
            "view sheet",
            "view",
            json!({"mode": "sheet", "spreads": "4-6"}),
            IMAGE + 60,
        ),
        (
            "view overview",
            "view",
            json!({"mode": "overview"}),
            IMAGE + 60,
        ),
        (
            "edit (one spread)",
            "edit",
            json!({"ops": ["background s4 #000000"]}),
            40,
        ),
        (
            "edit (every spread)",
            "edit",
            json!({"ops": ["frames s* border 0.5 #C9A227"]}),
            150,
        ),
        ("deliver (clean)", "deliver", json!({}), 60),
    ];
    for (what, name, args, most) in calls {
        let (_, size) = s.call(name, args).await;
        sizes.push((what, size, most));
    }
    // With the client's answers to a second proof: a mix of marks and five open comments.
    *s.host.client.lock().unwrap() = client_answers();
    let (_, size) = s.call("view", json!({})).await;
    sizes.push(("view outline + client answers", size, 650));
    let table: Vec<String> = sizes
        .iter()
        .map(|(what, size, most)| format!("{size:>6} / {most:<6} {what}"))
        .collect();
    let table = table.join("\n");
    println!("{table}");
    for (what, size, most) in &sizes {
        assert!(size <= most, "{what}: {size} > {most}\n{table}");
    }
}
