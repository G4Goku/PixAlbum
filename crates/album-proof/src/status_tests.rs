use album_doc::album_from_json;

use super::*;
use crate::feedback::PageNotes;
use crate::round::ProofPage;

/// The parity album: a cover, then spreads.
fn album() -> Album {
    album_from_json(include_bytes!("../../../fixtures/render/album.json")).unwrap()
}

/// A proof of the album as it is.
fn round(n: u32, album: &Album) -> ProofRound {
    ProofRound {
        n,
        id: format!("p{n}"),
        at_ms: f64::from(n),
        version: String::new(),
        folder: String::new(),
        zip: String::new(),
        pages: pages_now(album)
            .into_iter()
            .map(|(spread, s)| ProofPage {
                spread,
                hash: spread_hash(s),
            })
            .collect(),
    }
}

fn answer(
    n: u32,
    saved: &str,
    album: Option<Verdict>,
    pages: &[(Option<u32>, Verdict)],
) -> ClientFile {
    ClientFile {
        proof: format!("p{n}"),
        round: n,
        client: "Asha".into(),
        saved_at: saved.into(),
        imported_ms: 0.0,
        album_verdict: album,
        pages: pages
            .iter()
            .map(|&(spread, v)| PageNotes {
                spread,
                verdict: Some(v),
                comments: Vec::new(),
            })
            .collect(),
    }
}

fn state(s: &AlbumStatus, spread: Option<u32>) -> PageState {
    s.pages.iter().find(|p| p.spread == spread).unwrap().state
}

#[test]
fn pages_follow_the_answers_and_the_edits() {
    let mut a = album();
    let (first, second, third) = (a.spreads[0].id, a.spreads[1].id, a.spreads[2].id);
    let book = ProofBook {
        rounds: vec![round(1, &a)],
        feedback: vec![answer(
            1,
            "2026-12-29T10:00:00Z",
            Some(Verdict::Approved),
            &[
                (Some(first), Verdict::Approved),
                (Some(second), Verdict::Changes),
            ],
        )],
    };
    let s = status(&book, &a);
    assert!(s.proofed());
    assert_eq!(state(&s, Some(first)), PageState::Approved);
    assert_eq!(state(&s, Some(second)), PageState::Changes);
    assert_eq!(state(&s, Some(third)), PageState::Waiting);
    assert_eq!(state(&s, None), PageState::Waiting, "the cover");
    let first_page = s.pages.iter().find(|p| p.spread == Some(first)).unwrap();
    assert_eq!((first_page.round, first_page.proofed), (1, 1));
    assert_eq!(first_page.client, "Asha");
    assert_eq!(
        s.approved,
        Some(AlbumApproval {
            round: 1,
            client: "Asha".into(),
            changed: false
        })
    );
    assert_eq!(s.not_approved().len(), s.pages.len() - 1);

    // An approved spread edited, and a spread added: the album changed since its approval.
    a.spreads[0].elements.pop();
    let mut added = a.spreads[2].clone();
    added.id = 9999;
    a.spreads.push(added);
    let s = status(&book, &a);
    assert_eq!(state(&s, Some(first)), PageState::Changed);
    assert_eq!(state(&s, Some(9999)), PageState::New);
    assert!(s.approved.unwrap().changed);
}

#[test]
fn an_answer_holds_while_the_spread_is_unchanged() {
    let a = album();
    let first = a.spreads[0].id;
    // Proof 2 shows the same spread and is not answered yet.
    let mut book = ProofBook {
        rounds: vec![round(1, &a), round(2, &a)],
        feedback: vec![answer(1, "t1", None, &[(Some(first), Verdict::Approved)])],
    };
    let s = status(&book, &a);
    let page = &s.pages.iter().find(|p| p.spread == Some(first)).unwrap();
    assert_eq!(
        (page.state, page.round, page.proofed),
        (PageState::Approved, 1, 2)
    );
    assert_eq!(s.approved, None, "no word on the album");

    // A later answer wins; the album's latest word is not an approval.
    book.feedback.push(answer(
        2,
        "t2",
        Some(Verdict::Changes),
        &[(Some(first), Verdict::Changes)],
    ));
    let s = status(&book, &a);
    assert_eq!(state(&s, Some(first)), PageState::Changes);
    assert_eq!(s.approved, None);
}

#[test]
fn no_proof_means_every_page_is_new() {
    let a = album();
    let s = status(&ProofBook::default(), &a);
    assert!(!s.proofed());
    assert!(s.pages.iter().all(|p| p.state == PageState::New));
    assert_eq!(s.pages[0].spread, None, "the cover first");
    assert_eq!(s.pages.len(), a.spreads.len() + 1);
}
