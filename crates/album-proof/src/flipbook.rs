//! The flipbook: one HTML page of our own (`assets/proof/flipbook.{html,css,js}`, joined here)
//! that shows a proof's pages and takes the client's comments and approvals, with no network.
//! The proof's facts are inline, since a page opened from disk may not read the files beside
//! it; the images load from `spreads/` by relative links.

use serde::Serialize;

const HTML: &str = include_str!("../../../assets/proof/flipbook.html");
const CSS: &str = include_str!("../../../assets/proof/flipbook.css");
const JS: &str = include_str!("../../../assets/proof/flipbook.js");

/// The comments file format the page writes (`pixalbumComments`).
pub const COMMENTS_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize)]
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous: Option<u32>,
    pub pages: Vec<FlipbookPage>,
}

#[derive(Debug, Clone, Serialize)]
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub since: Option<Since>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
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
    fill(
        HTML,
        &[
            ("__TITLE__", &html_text(&title)),
            ("/*__STYLE__*/", CSS),
            ("/*__SCRIPT__*/", JS),
            ("__DATA__", &json),
        ],
    )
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
