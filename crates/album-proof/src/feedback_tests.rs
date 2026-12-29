use serde_json::json;

use super::*;
use crate::round::{ProofPage, ProofRound};

fn book() -> ProofBook {
    let page = |spread| ProofPage {
        spread,
        hash: "h".into(),
    };
    ProofBook {
        rounds: vec![ProofRound {
            n: 2,
            id: "p2".into(),
            at_ms: 1.0,
            version: "v.json".into(),
            folder: "f".into(),
            zip: "f.zip".into(),
            pages: vec![page(None), page(Some(5)), page(Some(10))],
        }],
        feedback: Vec::new(),
    }
}

/// A file as the flipbook's `commentsFile` writes it.
fn file(saved: &str) -> Value {
    json!({
        "pixalbumComments": 1,
        "proof": "p2",
        "album": "a1",
        "albumName": "Asha & Rahul",
        "round": 2,
        "client": " Asha ",
        "savedAt": saved,
        "albumVerdict": "approved",
        "albumAt": "t",
        "spreads": [
            { "spread": null, "label": "Cover", "verdict": null, "comments": [] },
            { "spread": 5, "label": "Spread 1", "verdict": "approved", "comments": [] },
            { "spread": 10, "label": "Spread 2", "verdict": "changes", "comments": [
                { "id": "c1", "text": "Make this photo brighter, please", "pin": [0.25, 1.4], "at": "t1" },
                { "id": "c2", "text": "Can we swap the big photo?", "pin": null, "at": "t2" },
                { "id": "c3", "text": "   ", "pin": null, "at": "t3" }
            ] },
            { "spread": 99, "label": "Spread 9", "verdict": "approved", "comments": [
                { "id": "c9", "text": "Not in this proof", "pin": null, "at": "t9" }
            ] }
        ]
    })
}

fn bytes(v: &Value) -> Vec<u8> {
    serde_json::to_vec(v).unwrap()
}

fn refused(book: &mut ProofBook, v: &Value) -> String {
    match import(book, "a1", &bytes(v), 9.0) {
        Err(ProofError::Comments(why)) => why,
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn a_file_is_kept_beside_its_round() {
    let mut book = book();
    let got = import(
        &mut book,
        "a1",
        &bytes(&file("2026-12-29T10:00:00.000Z")),
        9.0,
    )
    .unwrap();
    assert_eq!(
        got,
        Imported {
            round: 2,
            client: "Asha".into(),
            comments: 2,
            new_comments: 2,
            approved: 1,
            changes: 1,
            album_approved: true,
        }
    );
    assert_eq!(
        got.summary(),
        "2 comments (2 new) from Asha on proof 2: 1 spread approved, 1 needs changes; the album is approved"
    );
    let kept = &book.feedback[0];
    assert_eq!(
        kept.pages.len(),
        2,
        "the empty cover and the unknown spread are left out"
    );
    let notes = &kept.pages[1];
    assert_eq!(notes.spread, Some(10));
    assert_eq!(
        notes.comments[0].pin,
        Some([0.25, 1.0]),
        "pins stay on the page"
    );
    assert_eq!(notes.comments[1].pin, None);
    assert_eq!(open_count(&book), 2);

    let json = serde_json::to_vec(&book).unwrap();
    assert_eq!(serde_json::from_slice::<ProofBook>(&json).unwrap(), book);
    let before: ProofBook = serde_json::from_value(json!({ "rounds": [] })).unwrap();
    assert!(before.feedback.is_empty(), "an 11.1 book still reads");
}

#[test]
fn a_later_file_replaces_the_earlier_one_and_keeps_done_marks() {
    let mut book = book();
    import(
        &mut book,
        "a1",
        &bytes(&file("2026-12-29T10:00:00.000Z")),
        1.0,
    )
    .unwrap();
    assert!(set_done(&mut book, "p2", "c1", true));
    assert!(!set_done(&mut book, "p2", "nope", true));
    assert_eq!(open_count(&book), 1);

    let same = refused(&mut book, &file("2026-12-29T10:00:00.000Z"));
    assert_eq!(same, "These comments from Asha are already imported.");
    refused(&mut book, &file("2026-12-28T10:00:00.000Z"));

    let mut later = file("2026-12-30T08:00:00.000Z");
    later["spreads"][2]["comments"][2] =
        json!({ "id": "c4", "text": "One more", "pin": null, "at": "t4" });
    let got = import(&mut book, "a1", &bytes(&later), 2.0).unwrap();
    assert_eq!((got.comments, got.new_comments), (3, 1));
    assert_eq!(book.feedback.len(), 1);
    let comments = &book.feedback[0].pages[1].comments;
    assert!(comments[0].done, "c1 stays done");
    assert!(!comments[2].done);
    assert_eq!(open_count(&book), 2);

    let mut other = file("2026-12-29T10:00:00.000Z");
    other["client"] = json!("Rahul");
    import(&mut book, "a1", &bytes(&other), 3.0).unwrap();
    assert_eq!(
        book.feedback.len(),
        2,
        "another client's file is kept beside it"
    );
}

#[test]
fn files_for_something_else_are_refused() {
    let mut book = book();
    let mut v = file("t");
    v["album"] = json!("a2");
    assert_eq!(
        refused(&mut book, &v),
        "These comments answer a proof of another album."
    );
    let mut v = file("t");
    v["proof"] = json!("p9");
    assert!(refused(&mut book, &v).contains("no record of"));
    let mut v = file("t");
    v["pixalbumComments"] = json!(2);
    assert!(refused(&mut book, &v).contains("newer PixAlbum"));
    for junk in [
        json!({ "album": "a1" }),
        json!([1, 2]),
        json!({ "pixalbumComments": 0 }),
    ] {
        assert_eq!(
            refused(&mut book, &junk),
            "This is not a PixAlbum comments file."
        );
    }
    assert!(matches!(
        import(&mut book, "a1", b"{not json", 1.0),
        Err(ProofError::Comments(_))
    ));
    let big = vec![b' '; MAX_FILE + 1];
    assert!(refused_bytes(&mut book, &big).contains("too large"));
    assert!(book.feedback.is_empty());
}

fn refused_bytes(book: &mut ProofBook, bytes: &[u8]) -> String {
    match import(book, "a1", bytes, 1.0) {
        Err(ProofError::Comments(why)) => why,
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn long_text_is_cut_and_comments_are_capped() {
    let mut book = book();
    let mut v = file("t");
    let many: Vec<Value> = (0..MAX_COMMENTS + 20)
        .map(|i| json!({ "id": format!("c{i}"), "text": "x".repeat(MAX_TEXT + 50), "pin": [f64::MAX, -3.0], "at": "t" }))
        .collect();
    v["spreads"][2]["comments"] = Value::Array(many);
    let got = import(&mut book, "a1", &bytes(&v), 1.0).unwrap();
    assert_eq!(got.comments, MAX_COMMENTS);
    let first = &book.feedback[0].pages[1].comments[0];
    assert_eq!(first.text.chars().count(), MAX_TEXT);
    assert_eq!(first.pin, Some([1.0, 0.0]));
}
