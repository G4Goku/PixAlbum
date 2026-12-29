use album_doc::album_from_json;
use album_proof::{ClientFile, Comment, PageNotes, ProofPage, ProofRound};

use super::*;

/// The parity album: 160 × 60 mm spreads, a cover with spread id 110.
fn album() -> Album {
    album_from_json(include_bytes!("../../../../../fixtures/render/album.json")).unwrap()
}

#[test]
fn a_pin_finds_the_topmost_photo_under_it() {
    let a = album();
    // Spread 15: frame 67 (photo 1) lies over frame 62 (photo 2) and frame 65 (photo 1).
    assert_eq!(pin_photo(&a, 15, [80.0 / 160.0, 0.5]), Some(1));
    assert_eq!(pin_photo(&a, 15, [70.0 / 160.0, 10.0 / 60.0]), Some(2));
    assert_eq!(pin_photo(&a, 15, [0.01, 0.01]), None, "the background");
    assert_eq!(pin_photo(&a, 999, [0.5, 0.5]), None);
}

fn comment(id: &str, pin: Option<[f64; 2]>, done: bool) -> Comment {
    Comment {
        id: id.into(),
        text: format!("about {id}"),
        pin,
        at: "t".into(),
        done,
    }
}

#[test]
fn comments_follow_their_spreads() {
    let mut a = album();
    let page = |spread: Option<u32>, a: &Album| ProofPage {
        spread,
        hash: spread_hash(a.spread_by_id(spread.unwrap_or(110)).unwrap()),
    };
    let pages = vec![
        page(None, &a),
        page(Some(15), &a),
        page(Some(4), &a),
        page(Some(3), &a),
    ];
    let book = ProofBook {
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
            saved_at: "s".into(),
            imported_ms: 0.0,
            album_verdict: Some(Verdict::Approved),
            pages: vec![
                PageNotes {
                    spread: None,
                    verdict: None,
                    comments: vec![comment("c1", None, false)],
                },
                PageNotes {
                    spread: Some(15),
                    verdict: Some(Verdict::Changes),
                    comments: vec![
                        comment("c2", Some([0.5, 0.5]), false),
                        comment("c3", None, true),
                    ],
                },
                PageNotes {
                    spread: Some(4),
                    verdict: None,
                    comments: vec![comment("c4", None, false)],
                },
                PageNotes {
                    spread: Some(3),
                    verdict: None,
                    comments: vec![comment("c5", None, false)],
                },
            ],
        }],
    };
    // Since the proof: spread 4 was edited and spread 3 deleted.
    a.spreads
        .iter_mut()
        .find(|s| s.id == 4)
        .unwrap()
        .elements
        .pop();
    a.spreads.retain(|s| s.id != 3);

    let v = views(&a, &book);
    assert_eq!(v.files.len(), 1);
    let f = &v.files[0];
    assert_eq!((f.comments, f.open, f.album_approved), (5, 4, true));
    let by = |id: &str| {
        v.comments
            .iter()
            .find(|c| c.key == format!("p1/{id}"))
            .unwrap()
    };
    assert_eq!(by("c1").spread, 110, "the cover");
    assert_eq!(
        (by("c2").spread, by("c2").photo, by("c2").changed),
        (15, Some(1), false)
    );
    assert!(by("c3").done);
    assert_eq!((by("c4").spread, by("c4").changed), (4, true));
    assert_eq!(by("c5").spread, 0, "its spread is gone");
}
