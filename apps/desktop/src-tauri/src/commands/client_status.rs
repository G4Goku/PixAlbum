//! Where the client stands on the album (Step 11.3), for the editor, the Export page and
//! Claude's `view`: each page approved, needing changes, changed since its proof, waiting or
//! new, and the album's approval. Worked out by `album_proof::status`.

use album_core::Error;
use album_doc::Album;
use album_mcp::{ClientNotes, Note, PageMark};
use album_proof::{AlbumStatus, PageState, ProofBook, load_book, status};
use serde::Serialize;
use specta::Type;

use crate::commands::client_comments::views;
use crate::commands::export::{album_now, project_of};
use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SpreadState {
    Approved,
    Changes,
    Changed,
    Waiting,
    New,
}

impl From<PageState> for SpreadState {
    fn from(s: PageState) -> Self {
        match s {
            PageState::Approved => Self::Approved,
            PageState::Changes => Self::Changes,
            PageState::Changed => Self::Changed,
            PageState::Waiting => Self::Waiting,
            PageState::New => Self::New,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct PageStatusView {
    /// The editor's spread id, the cover's included.
    pub spread: u32,
    pub state: SpreadState,
    /// The proof the client's answer is about; 0 without one.
    pub round: u32,
    pub client: String,
    /// The latest proof that showed it; 0 when none did.
    pub proofed: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AlbumApprovalView {
    pub round: u32,
    pub client: String,
    /// The album changed since that proof.
    pub changed: bool,
}

/// Each page's status with editor spread ids (the cover's spread id for the cover).
pub(crate) fn page_views(album: &Album, s: &AlbumStatus) -> Vec<PageStatusView> {
    let cover = album.cover.as_ref().map(|c| c.spread.id);
    s.pages
        .iter()
        .filter_map(|p| {
            Some(PageStatusView {
                spread: p.spread.or(cover)?,
                state: p.state.into(),
                round: p.round,
                client: p.client.clone(),
                proofed: p.proofed,
            })
        })
        .collect()
}

pub(crate) fn approval_view(s: &AlbumStatus) -> Option<AlbumApprovalView> {
    s.approved.as_ref().map(|a| AlbumApprovalView {
        round: a.round,
        client: a.client.clone(),
        changed: a.changed,
    })
}

/// The client's side of the album for Claude's `view`: pages numbered from 1 (the cover 0),
/// the album's approval, and the open comments on spreads still in the album.
pub(crate) fn client_notes(state: &AppState, album: &str) -> Result<ClientNotes, Error> {
    let (root, _) = project_of(state)?;
    let album = album_now(state, album)?;
    let book = load_book(&root, &album.id);
    Ok(notes_for(&album, &book))
}

pub(crate) fn notes_for(album: &Album, book: &ProofBook) -> ClientNotes {
    let Some(latest) = book.latest() else {
        return ClientNotes::default();
    };
    let number = |id: u32| {
        if album.is_cover(id) {
            Some(0)
        } else {
            album
                .spreads
                .iter()
                .position(|s| s.id == id)
                .map(|i| i as u32 + 1)
        }
    };
    let s = status(book, album);
    let pages = s
        .pages
        .iter()
        .filter_map(|p| {
            let n = match p.spread {
                None => 0,
                Some(id) => number(id)?,
            };
            let mark = match p.state {
                PageState::Approved => PageMark::Approved,
                PageState::Changes => PageMark::Changes,
                PageState::Changed => PageMark::Changed,
                PageState::Waiting => PageMark::Waiting,
                PageState::New => PageMark::New,
            };
            Some((n, mark))
        })
        .collect();
    let notes = views(album, book)
        .comments
        .into_iter()
        .filter(|c| !c.done && c.spread != 0)
        .filter_map(|c| {
            Some(Note {
                spread: number(c.spread)?,
                photo: c.photo,
                text: c.text,
                changed: c.changed,
            })
        })
        .collect();
    ClientNotes {
        proof: latest.n,
        pages,
        album: s.approved.map(|a| (a.round, a.changed)),
        notes,
    }
}

#[cfg(test)]
mod tests {
    use album_doc::album_from_json;
    use album_proof::{ClientFile, PageNotes, ProofPage, ProofRound, Verdict, spread_hash};

    use super::*;

    /// The parity album: a cover (spread id 110), then spreads.
    fn album() -> Album {
        album_from_json(include_bytes!("../../../../../fixtures/render/album.json")).unwrap()
    }

    fn book(a: &Album) -> ProofBook {
        let mut pages = vec![ProofPage {
            spread: None,
            hash: spread_hash(&a.cover.as_ref().unwrap().spread),
        }];
        pages.extend(a.spreads.iter().map(|s| ProofPage {
            spread: Some(s.id),
            hash: spread_hash(s),
        }));
        let verdict = |spread, v| PageNotes {
            spread,
            verdict: Some(v),
            comments: Vec::new(),
        };
        ProofBook {
            rounds: vec![ProofRound {
                n: 1,
                id: "p1".into(),
                at_ms: 0.0,
                version: String::new(),
                folder: String::new(),
                zip: String::new(),
                pages,
            }],
            feedback: vec![ClientFile {
                proof: "p1".into(),
                round: 1,
                client: "Asha".into(),
                saved_at: "t".into(),
                imported_ms: 0.0,
                album_verdict: Some(Verdict::Approved),
                pages: vec![
                    verdict(None, Verdict::Approved),
                    verdict(Some(a.spreads[1].id), Verdict::Changes),
                ],
            }],
        }
    }

    #[test]
    fn pages_are_numbered_for_claude_and_keyed_by_id_for_the_editor() {
        let mut a = album();
        let b = book(&a);
        a.spreads[2].elements.pop();
        let notes = notes_for(&a, &b);
        assert_eq!(notes.proof, 1);
        assert_eq!(notes.album, Some((1, true)), "changed since the approval");
        assert_eq!(
            &notes.pages[..4],
            &[
                (0, PageMark::Approved),
                (1, PageMark::Waiting),
                (2, PageMark::Changes),
                (3, PageMark::Changed),
            ]
        );
        let views = page_views(&a, &status(&b, &a));
        assert_eq!(views[0].spread, 110, "the cover by its spread id");
        assert_eq!(views[0].state, SpreadState::Approved);
        assert_eq!((views[2].round, views[2].client.as_str()), (1, "Asha"));
        assert_eq!(notes_for(&a, &ProofBook::default()), ClientNotes::default());
    }
}
