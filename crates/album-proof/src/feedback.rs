//! The client's answer to a proof: the comments file the flipbook saves (`pixalbumComments`),
//! checked and kept in the album's proof book beside the round it answers. Comments are marked
//! done in the app as they are dealt with; a later file from the same client and proof takes
//! the earlier one's place and keeps those marks.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ProofError;
use crate::flipbook::COMMENTS_VERSION;
use crate::round::ProofBook;

/// The largest comments file read.
/// (500 comments of 4,000 characters, 3 bytes each in Indian scripts, fit.)
pub const MAX_FILE: usize = 8 * 1024 * 1024;
const MAX_TEXT: usize = 4000;
const MAX_COMMENTS: usize = 500;
const MAX_NAME: usize = 120;
const MAX_WORD: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Approved,
    Changes,
}

/// One comments file as imported.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientFile {
    /// The proof's id (`ProofRound::id`) and number.
    pub proof: String,
    pub round: u32,
    pub client: String,
    /// When the client saved it (ISO 8601, from their browser).
    pub saved_at: String,
    pub imported_ms: f64,
    pub album_verdict: Option<Verdict>,
    pub pages: Vec<PageNotes>,
}

/// A page's verdict and comments; `spread: None` is the cover.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageNotes {
    pub spread: Option<u32>,
    pub verdict: Option<Verdict>,
    pub comments: Vec<Comment>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    pub id: String,
    pub text: String,
    /// Where the client pinned it, as fractions of the trimmed page.
    pub pin: Option<[f64; 2]>,
    pub at: String,
    #[serde(default)]
    pub done: bool,
}

/// What an import brought in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Imported {
    pub round: u32,
    pub client: String,
    pub comments: usize,
    /// Comments not in an earlier file from the same client and proof.
    pub new_comments: usize,
    pub approved: usize,
    pub changes: usize,
    pub album_approved: bool,
}

impl Imported {
    /// "5 comments (3 new) from Asha on proof 2: 4 spreads approved, 1 needs changes".
    pub fn summary(&self) -> String {
        let s = |n: usize| if n == 1 { "" } else { "s" };
        let mut out = format!(
            "{} comment{} ({} new) from {} on proof {}: {} spread{} approved, {} need{} changes",
            self.comments,
            s(self.comments),
            self.new_comments,
            self.client,
            self.round,
            self.approved,
            s(self.approved),
            self.changes,
            if self.changes == 1 { "s" } else { "" },
        );
        if self.album_approved {
            out.push_str("; the album is approved");
        }
        out
    }
}

/// Checks a comments file against the album's proofs and keeps it in `book`.
pub fn import(
    book: &mut ProofBook,
    album_id: &str,
    bytes: &[u8],
    now_ms: f64,
) -> Result<Imported, ProofError> {
    let refuse = |why: &str| ProofError::Comments(why.to_owned());
    let not_ours = || refuse("This is not a PixAlbum comments file.");
    if bytes.len() > MAX_FILE {
        return Err(refuse("This file is too large to be a comments file."));
    }
    let v: Value = serde_json::from_slice(bytes).map_err(|_| not_ours())?;
    let version = v
        .get("pixalbumComments")
        .and_then(Value::as_u64)
        .filter(|&n| n >= 1)
        .ok_or_else(not_ours)?;
    if version > u64::from(COMMENTS_VERSION) {
        return Err(refuse(
            "These comments come from a newer PixAlbum. Update PixAlbum to read them.",
        ));
    }
    if v.get("album").and_then(Value::as_str) != Some(album_id) {
        return Err(refuse("These comments answer a proof of another album."));
    }
    let proof = v.get("proof").and_then(Value::as_str).unwrap_or_default();
    let round =
        book.rounds.iter().find(|r| r.id == proof).ok_or_else(|| {
            refuse("These comments answer a proof this project has no record of.")
        })?;

    let client = match cut(text_of(&v, "client").trim(), MAX_NAME) {
        name if name.is_empty() => "The client".to_owned(),
        name => name,
    };
    let saved_at = cut(text_of(&v, "savedAt"), MAX_WORD);
    let mut count = 0;
    let mut pages = Vec::new();
    for page in v
        .get("spreads")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let spread = page
            .get("spread")
            .and_then(Value::as_u64)
            .and_then(|n| u32::try_from(n).ok());
        if !round.pages.iter().any(|p| p.spread == spread) {
            continue;
        }
        let mut comments = Vec::new();
        for c in page
            .get("comments")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let text = cut(text_of(c, "text").trim(), MAX_TEXT);
            if text.is_empty() || count >= MAX_COMMENTS {
                continue;
            }
            count += 1;
            let id = match cut(text_of(c, "id"), MAX_WORD) {
                id if id.is_empty() => format!("c{count}"),
                id => id,
            };
            comments.push(Comment {
                id,
                text,
                pin: pin_of(c.get("pin")),
                at: cut(text_of(c, "at"), MAX_WORD),
                done: false,
            });
        }
        let verdict = verdict_of(page.get("verdict"));
        if verdict.is_some() || !comments.is_empty() {
            pages.push(PageNotes {
                spread,
                verdict,
                comments,
            });
        }
    }
    let mut file = ClientFile {
        proof: proof.to_owned(),
        round: round.n,
        client,
        saved_at,
        imported_ms: now_ms,
        album_verdict: verdict_of(v.get("albumVerdict")).filter(|v| *v == Verdict::Approved),
        pages,
    };

    let earlier = book
        .feedback
        .iter()
        .position(|f| f.proof == file.proof && f.client == file.client);
    let mut new_comments = count;
    if let Some(i) = earlier {
        let old = &book.feedback[i];
        if old.saved_at >= file.saved_at {
            return Err(refuse(&format!(
                "These comments from {} are already imported.",
                file.client
            )));
        }
        let done: Vec<&str> = comments(old)
            .filter(|c| c.done)
            .map(|c| c.id.as_str())
            .collect();
        let known: Vec<&str> = comments(old).map(|c| c.id.as_str()).collect();
        new_comments = comments(&file)
            .filter(|c| !known.contains(&c.id.as_str()))
            .count();
        for c in file.pages.iter_mut().flat_map(|p| p.comments.iter_mut()) {
            c.done = done.contains(&c.id.as_str());
        }
        book.feedback.remove(i);
    }
    let verdicts = |want: Verdict| {
        file.pages
            .iter()
            .filter(|p| p.verdict == Some(want))
            .count()
    };
    let imported = Imported {
        round: file.round,
        client: file.client.clone(),
        comments: count,
        new_comments,
        approved: verdicts(Verdict::Approved),
        changes: verdicts(Verdict::Changes),
        album_approved: file.album_verdict == Some(Verdict::Approved),
    };
    book.feedback.push(file);
    Ok(imported)
}

/// Marks a comment done or open again; false when there is no such comment.
pub fn set_done(book: &mut ProofBook, proof: &str, comment: &str, done: bool) -> bool {
    let found = book
        .feedback
        .iter_mut()
        .filter(|f| f.proof == proof)
        .flat_map(|f| f.pages.iter_mut())
        .flat_map(|p| p.comments.iter_mut())
        .find(|c| c.id == comment);
    match found {
        Some(c) => {
            c.done = done;
            true
        }
        None => false,
    }
}

/// Comments not yet marked done, over every file.
pub fn open_count(book: &ProofBook) -> usize {
    book.feedback
        .iter()
        .flat_map(comments)
        .filter(|c| !c.done)
        .count()
}

fn comments(file: &ClientFile) -> impl Iterator<Item = &Comment> {
    file.pages.iter().flat_map(|p| p.comments.iter())
}

fn text_of<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn verdict_of(v: Option<&Value>) -> Option<Verdict> {
    match v.and_then(Value::as_str) {
        Some("approved") => Some(Verdict::Approved),
        Some("changes") => Some(Verdict::Changes),
        _ => None,
    }
}

fn pin_of(v: Option<&Value>) -> Option<[f64; 2]> {
    let a = v?.as_array()?;
    let [x, y] = a.as_slice() else { return None };
    let clamp = |v: &Value| {
        v.as_f64()
            .filter(|n| n.is_finite())
            .map(|n| n.clamp(0.0, 1.0))
    };
    Some([clamp(x)?, clamp(y)?])
}

fn cut(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

#[cfg(test)]
#[path = "feedback_tests.rs"]
mod tests;
