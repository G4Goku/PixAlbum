//! The flipbook: one HTML page of our own (`assets/proof/flipbook*.{html,css,js}`, joined here)
//! that shows a proof's pages and takes the client's comments and approvals, with no network.
//! The proof's facts are inline, since a page opened from disk may not read the files beside
//! it; the images load from `spreads/` by relative links. The same page, read back from a
//! proof's folder, is served on the studio's network in share mode (`share.rs`).

use serde::{Deserialize, Serialize};

const HTML: &str = include_str!("../../../assets/proof/flipbook.html");
const CSS: &str = include_str!("../../../assets/proof/flipbook.css");
const CSS_NOTES: &str = include_str!("../../../assets/proof/flipbook-notes.css");
const JS: &str = include_str!("../../../assets/proof/flipbook.js");
const JS_PAGE: &str = include_str!("../../../assets/proof/flipbook-page.js");

/// Opened from disk: no network at all.
const CSP_OFFLINE: &str = "default-src 'none'; img-src 'self' data: file:; style-src 'unsafe-inline'; script-src 'unsafe-inline'; base-uri 'none'; form-action 'none'";
/// Served by the app: the page may send its comments back to where it came from, and only there.
const CSP_SHARE: &str = "default-src 'none'; img-src 'self' data:; style-src 'unsafe-inline'; script-src 'unsafe-inline'; connect-src 'self'; base-uri 'none'; form-action 'none'";
/// How `flipbook-page.js`'s import of the rules ends; the import is dropped when they are joined.
const IMPORT_END: &str = "from \"./flipbook.js\";";
const DATA_START: &str = r#"id="proof">"#;

/// The comments file format the page writes (`pixalbumComments`).
pub const COMMENTS_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlipbookData {
    pub proof: String,
    pub album: String,
    pub album_name: String,
    pub studio: Option<String>,
    pub round: u32,
    pub at_ms: f64,
    pub comments_version: u32,
    /// The proof before this one, which `FlipbookPage::since` compares with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous: Option<u32>,
    /// Served on the studio's network: the page sends its comments instead of saving a file.
    #[serde(default, skip_serializing_if = "is_false")]
    pub share: bool,
    pub pages: Vec<FlipbookPage>,
}

fn is_false(b: &bool) -> bool {
    !b
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FlipbookPage {
    /// The spread's id; `None` for the cover.
    pub spread: Option<u32>,
    pub label: String,
    /// Relative to the page, e.g. `spreads/03.jpg`.
    pub file: String,
    pub width: u32,
    pub height: u32,
    /// What happened to the page since the previous proof.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<Since>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Since {
    Changed,
    New,
}

/// The page for a proof.
pub fn page(data: &FlipbookData) -> String {
    let json = script_json(&serde_json::to_string(data).unwrap_or_else(|_| "{}".into()));
    let title = match &data.studio {
        Some(s) => format!("{} · Proof {} · {}", data.album_name, data.round, s),
        None => format!("{} · Proof {}", data.album_name, data.round),
    };
    let csp = if data.share { CSP_SHARE } else { CSP_OFFLINE };
    fill(
        HTML,
        &[
            ("__TITLE__", &html_text(&title)),
            ("__CSP__", csp),
            ("/*__STYLE__*/", &format!("{CSS}\n{CSS_NOTES}")),
            ("/*__SCRIPT__*/", &script()),
            ("__DATA__", &json),
        ],
    )
}

/// The proof's facts, read back from a page `page` made.
pub fn read_data(html: &str) -> Option<FlipbookData> {
    let start = html.find(DATA_START)? + DATA_START.len();
    let end = start + html[start..].find("</script>")?;
    serde_json::from_str(&html[start..end]).ok()
}

/// A proof's page, made again to be served on the studio's network.
pub fn share_page(html: &str) -> Option<String> {
    let mut data = read_data(html)?;
    data.share = true;
    Some(page(&data))
}

/// The rules, then the page's wiring without its import of them: one inline module.
fn script() -> String {
    let wiring = match JS_PAGE.split_once(IMPORT_END) {
        Some((head, rest)) => format!("{}{rest}", &head[..head.find("import").unwrap_or(0)]),
        None => JS_PAGE.to_owned(),
    };
    format!("{JS}\n{wiring}")
}

/// The template with each placeholder replaced in one pass, so text put in is never read again
/// as a placeholder.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out =
        String::with_capacity(template.len() + values.iter().map(|(_, v)| v.len()).sum::<usize>());
    let mut rest = template;
    while let Some((at, key, value)) = values
        .iter()
        .filter_map(|(k, v)| rest.find(k).map(|at| (at, *k, *v)))
        .min_by_key(|(at, _, _)| *at)
    {
        out.push_str(&rest[..at]);
        out.push_str(value);
        rest = &rest[at + key.len()..];
    }
    out.push_str(rest);
    out
}

/// JSON safe inside a `<script>` element: no `<`, `>` or `&` to end it or open a comment, and
/// no line separators that older parsers take as line ends.
fn script_json(json: &str) -> String {
    json.replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

fn html_text(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(name: &str) -> FlipbookData {
        FlipbookData {
            proof: "abc".into(),
            album: "a1".into(),
            album_name: name.into(),
            studio: Some("Lumen & Co".into()),
            round: 2,
            at_ms: 1.0,
            comments_version: COMMENTS_VERSION,
            previous: Some(1),
            share: false,
            pages: vec![FlipbookPage {
                spread: Some(4),
                label: "Spread 1".into(),
                file: "spreads/01.jpg".into(),
                width: 1600,
                height: 800,
                since: Some(Since::Changed),
            }],
        }
    }

    fn inline_json(page: &str) -> serde_json::Value {
        let start = page.find(r#"id="proof">"#).unwrap() + r#"id="proof">"#.len();
        let end = start + page[start..].find("</script>").unwrap();
        serde_json::from_str(&page[start..end]).unwrap()
    }

    #[test]
    fn the_page_holds_its_data_and_code() {
        let page = page(&data("Asha & Rahul"));
        assert!(page.starts_with("<!doctype html>"));
        assert!(!page.contains("__DATA__") && !page.contains("/*__SCRIPT__*/"));
        assert!(page.contains("<title>Asha &amp; Rahul · Proof 2 · Lumen &amp; Co</title>"));
        let json = inline_json(&page);
        assert_eq!(json["albumName"], "Asha & Rahul");
        assert_eq!(json["pages"][0]["file"], "spreads/01.jpg");
        assert_eq!(json["pages"][0]["spread"], 4);
        assert!(page.contains("Content-Security-Policy"));
        assert!(page.contains("img-src 'self' data: file:") && !page.contains("connect-src"));
        assert!(page.contains(".notes {"), "both style files");
    }

    #[test]
    fn the_two_scripts_join_into_one() {
        let page = page(&data("A"));
        assert_eq!(page.matches("function start()").count(), 1);
        assert!(page.contains("export function sendWords"));
        assert!(!page.contains("import {") && !page.contains("./flipbook.js"));
        assert!(
            page.contains("// The proof page's wiring"),
            "its comment stays"
        );
    }

    #[test]
    fn a_proof_page_is_served_again_in_share_mode() {
        let offline = page(&data("Asha & Rahul"));
        let back = read_data(&offline).unwrap();
        assert_eq!(back.album_name, "Asha & Rahul");
        assert_eq!(back.pages[0].since, Some(Since::Changed));
        assert!(!back.share);
        let shared = share_page(&offline).unwrap();
        assert_eq!(inline_json(&shared)["share"], true);
        assert!(shared.contains("connect-src 'self'") && !shared.contains("file:"));
        assert!(read_data("<p>not a proof</p>").is_none());
    }

    #[test]
    fn placeholders_put_in_are_not_filled_again() {
        assert_eq!(fill("a X b Y", &[("X", "Y"), ("Y", "X")]), "a Y b X");
    }

    #[test]
    fn a_name_cannot_break_out_of_the_page() {
        let evil = "</script><script>alert(1)</script><!-- \u{2028}";
        let page = page(&data(evil));
        assert_eq!(
            page.matches("</script>").count(),
            2,
            "only the page's own scripts end"
        );
        assert!(!page.contains("<script>alert"));
        assert_eq!(inline_json(&page)["albumName"], evil);
    }
}
