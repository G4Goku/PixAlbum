//! Where the client stands on each page of the album (Step 11.3): approved, changes asked,
//! changed since the proof they saw, waiting for an answer, or never proofed; and whether they
//! approved the album. Worked out from the proof book and the album as it is now, by comparing
//! each page's hash with the one in the proof.

use album_doc::{Album, Spread};
use serde::Serialize;

use crate::feedback::{ClientFile, Verdict};
use crate::round::{ProofBook, ProofRound, spread_hash};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PageState {
    /// Approved, and unchanged since.
    Approved,
    /// The client asked for changes, and it has not changed since.
    Changes,
    /// Changed since the latest proof that showed it.
    Changed,
    /// In a proof, with no answer about it as it is now.
    Waiting,
    /// In no proof yet.
    New,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageStatus {
    /// The spread's id; `None` for the cover.
    pub spread: Option<u32>,
    pub state: PageState,
    /// The proof the verdict answers (`Approved`, `Changes`); 0 otherwise.
    pub round: u32,
    /// Who gave the verdict.
    pub client: String,
    /// The latest proof that showed the page; 0 when none did.
    pub proofed: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlbumApproval {
    pub round: u32,
    pub client: String,
    /// A page changed, or one was added or removed, since that proof.
    pub changed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlbumStatus {
    /// The cover first, when there is one, then the spreads in album order.
    pub pages: Vec<PageStatus>,
    /// The client's latest word on the whole album, when it is an approval.
    pub approved: Option<AlbumApproval>,
}

impl AlbumStatus {
    /// Pages that are not approved as they are now.
    pub fn not_approved(&self) -> Vec<&PageStatus> {
        self.pages
            .iter()
            .filter(|p| p.state != PageState::Approved)
            .collect()
    }

    /// Whether any proof of the album was made.
    pub fn proofed(&self) -> bool {
        self.pages.iter().any(|p| p.proofed > 0)
    }
}

/// The album's pages now, keyed as proofs key them: the cover as `None`.
fn pages_now(album: &Album) -> Vec<(Option<u32>, &Spread)> {
    let cover = album.cover.as_ref().map(|c| (None, &c.spread));
    cover
        .into_iter()
        .chain(album.spreads.iter().map(|s| (Some(s.id), s)))
        .collect()
}

fn hash_in(round: &ProofRound, page: Option<u32>) -> Option<&str> {
    round
        .pages
        .iter()
        .find(|p| p.spread == page)
        .map(|p| p.hash.as_str())
}

/// Client files, oldest answer first: by proof, then by when the client saved.
fn answers(book: &ProofBook) -> Vec<&ClientFile> {
    let mut files: Vec<&ClientFile> = book.feedback.iter().collect();
    files.sort_by(|a, b| {
        a.round
            .cmp(&b.round)
            .then_with(|| a.saved_at.cmp(&b.saved_at))
    });
    files
}

pub fn status(book: &ProofBook, album: &Album) -> AlbumStatus {
    let mut rounds: Vec<&ProofRound> = book.rounds.iter().collect();
    rounds.sort_by_key(|r| r.n);
    let files = answers(book);
    let round_of = |n: u32| rounds.iter().find(|r| r.n == n).copied();

    let pages = pages_now(album)
        .into_iter()
        .map(|(key, spread)| {
            let now = spread_hash(spread);
            let latest = rounds
                .iter()
                .rev()
                .find_map(|r| hash_in(r, key).map(|h| (r.n, h)));
            let mut page = PageStatus {
                spread: key,
                state: PageState::New,
                round: 0,
                client: String::new(),
                proofed: 0,
            };
            let Some((proofed, then)) = latest else {
                return page;
            };
            page.proofed = proofed;
            if then != now {
                page.state = PageState::Changed;
                return page;
            }
            // The latest verdict on the page as it is now.
            let verdict = files.iter().rev().find_map(|f| {
                let v = f.pages.iter().find(|p| p.spread == key)?.verdict?;
                let same = round_of(f.round).and_then(|r| hash_in(r, key)) == Some(now.as_str());
                same.then_some((v, f))
            });
            match verdict {
                Some((v, f)) => {
                    page.state = match v {
                        Verdict::Approved => PageState::Approved,
                        Verdict::Changes => PageState::Changes,
                    };
                    page.round = f.round;
                    page.client = f.client.clone();
                }
                None => page.state = PageState::Waiting,
            }
            page
        })
        .collect();

    let approved = files
        .iter()
        .rev()
        .find(|f| f.album_verdict.is_some())
        .filter(|f| f.album_verdict == Some(Verdict::Approved))
        .map(|f| AlbumApproval {
            round: f.round,
            client: f.client.clone(),
            changed: round_of(f.round).is_none_or(|r| changed_since(r, album)),
        });
    AlbumStatus { pages, approved }
}

/// Whether the album's pages differ from the ones `round` showed.
fn changed_since(round: &ProofRound, album: &Album) -> bool {
    let now = pages_now(album);
    now.len() != round.pages.len()
        || now
            .iter()
            .any(|(key, spread)| hash_in(round, *key) != Some(spread_hash(spread).as_str()))
}

#[cfg(test)]
#[path = "status_tests.rs"]
mod tests;
