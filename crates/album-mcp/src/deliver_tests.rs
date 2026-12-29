use std::sync::Arc;

use super::*;
use crate::fake::FakeHost;

fn run(host: &Arc<FakeHost>, args: DeliverArgs) -> Result<String, String> {
    deliver(host.as_ref(), args)
}

fn args(action: &str, album: &str, range: &str) -> DeliverArgs {
    let some = |s: &str| (!s.is_empty()).then(|| s.to_string());
    DeliverArgs {
        action: some(action),
        album: some(album),
        range: some(range),
        dest: None,
    }
}

fn finding(error: bool, spread: Option<u32>, photo: Option<i64>, problem: &str) -> Finding {
    Finding {
        error,
        spread,
        photo,
        problem: problem.into(),
    }
}

fn tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

#[test]
fn preflight_of_a_clean_album() {
    let host = FakeHost::wedding();
    let text = run(&host, args("", "wedding", "")).unwrap();
    insta::assert_snapshot!(text, @r"
    album 1a2b3c4d Wedding · 30 spreads · 300 dpi, JPEG 95, sRGB
    No problems found: ready to export.
    ");
    assert_eq!(
        host.delivered.lock().unwrap()[0],
        ("1a2b3c4d".into(), vec![], None)
    );
}

#[test]
fn preflight_lists_problems_in_a_table() {
    let host = FakeHost::wedding();
    *host.findings.lock().unwrap() = vec![
        finding(false, None, None, "30 spreads, print takes at most 24"),
        finding(true, Some(7), Some(233), "missing"),
        finding(false, Some(9), Some(12), "190 ppi < 300 dpi"),
        finding(false, Some(9), None, "empty frame"),
    ];
    let text = run(&host, args("preflight", "1a2b3c4d", "7-9, 1")).unwrap();
    insta::assert_snapshot!(text, @r"
    album 1a2b3c4d Wedding · spreads 1,7-9 of 30 · 300 dpi, JPEG 95, sRGB
    errors 1 · warnings 3
    level|spread|photo|problem
    warn|||30 spreads, print takes at most 24
    error|s07|p0233|missing
    warn|s09|p0012|190 ppi < 300 dpi
    warn|s09||empty frame
    ");
    assert_eq!(host.delivered.lock().unwrap()[0].1, vec![1, 7, 8, 9]);
}

#[test]
fn long_lists_stop_at_thirty_rows_within_budget() {
    let host = FakeHost::wedding();
    *host.findings.lock().unwrap() = (1..=45)
        .map(|n| finding(false, Some(n % 30 + 1), Some(n.into()), "190 ppi < 300 dpi"))
        .collect();
    let text = run(&host, args("", "Wedding", "")).unwrap();
    assert_eq!(text.lines().count(), 1 + 2 + 30 + 1);
    assert!(text.ends_with("\nand 15 more"));
    assert!(tokens(&text) <= 400, "{} tokens", tokens(&text));
}

#[test]
fn export_starts_a_job_and_names_the_warnings() {
    let host = FakeHost::wedding();
    *host.findings.lock().unwrap() =
        vec![finding(false, Some(3), Some(5), "used 2 times, first s01")];
    let mut a = args("export", "Reception", "");
    a.dest = Some(" D:/Prints ".into());
    let text = run(&host, a).unwrap();
    insta::assert_snapshot!(text, @r"
    album 5e6f7a8b Reception · 12 spreads · 300 dpi, JPEG 95, sRGB
    Export started: job 7 to D:/Prints
    warnings 1: s03 p0005 used 2 times, first s01
    Follow it with status wait_s=20.
    ");
    assert!(tokens(&text) <= 60);
    let calls = host.delivered.lock().unwrap();
    assert_eq!(
        calls[1],
        ("5e6f7a8b".into(), vec![], Some("D:/Prints".into()))
    );
}

#[test]
fn export_with_errors_does_not_start() {
    let host = FakeHost::wedding();
    *host.findings.lock().unwrap() = vec![finding(true, Some(2), Some(4), "missing")];
    let text = run(&host, args("export", "Wedding", "2")).unwrap();
    insta::assert_snapshot!(text, @r"
    album 1a2b3c4d Wedding · spread 2 of 30 · 300 dpi, JPEG 95, sRGB
    errors 1 · warnings 0
    level|spread|photo|problem
    error|s02|p0004|missing
    Export not started: fix the errors first.
    ");
    assert_eq!(host.delivered.lock().unwrap().len(), 1);
}

#[test]
fn the_album_is_the_open_one_or_the_only_one() {
    let mut host = Arc::into_inner(FakeHost::wedding()).unwrap();
    assert_eq!(
        deliver(&host, DeliverArgs::default()).unwrap_err(),
        "Say which album: 1a2b3c4d Wedding (30 spreads), 5e6f7a8b Reception (12 spreads)."
    );
    host.albums[1].open = true;
    assert!(
        deliver(&host, DeliverArgs::default())
            .unwrap()
            .starts_with("album 5e6f7a8b")
    );
    host.albums.truncate(1);
    assert!(
        deliver(&host, DeliverArgs::default())
            .unwrap()
            .starts_with("album 1a2b3c4d")
    );
    assert_eq!(
        deliver(&host, args("", "Party", "")).unwrap_err(),
        "No album \"Party\". Albums: 1a2b3c4d Wedding (30 spreads)."
    );
    host.albums.push(host.albums[0].clone());
    host.albums[1].id = "99999999".into();
    assert!(
        deliver(&host, args("", "WEDDING", ""))
            .unwrap_err()
            .starts_with("2 albums are named")
    );
    host.albums.clear();
    assert_eq!(
        deliver(&host, DeliverArgs::default()).unwrap_err(),
        "No albums yet: build new=\"Name\" makes one."
    );
    assert_eq!(
        run(&FakeHost::empty(), DeliverArgs::default()).unwrap_err(),
        "No project open: open one in PixAlbum first."
    );
}

#[test]
fn ranges() {
    assert_eq!(parse_range(None, 30), Ok(vec![]));
    assert_eq!(parse_range(Some(" all "), 30), Ok(vec![]));
    assert_eq!(parse_range(Some("s3, 1-2,2"), 30), Ok(vec![1, 2, 3]));
    assert_eq!(
        parse_range(Some("29-31"), 30).unwrap_err(),
        "Spreads are 1 to 30; 31 is not one."
    );
    assert_eq!(
        parse_range(Some("5-2"), 30).unwrap_err(),
        "Write range like 1-10,12, not \"5-2\"."
    );
    assert!(parse_range(Some("one"), 30).is_err());
    assert!(parse_range(Some(","), 30).is_err());
    assert_eq!(range_text(&[1, 2, 3, 5, 7, 8]), "1-3,5,7-8");
    assert_eq!(
        run(&FakeHost::wedding(), args("ship", "", "")).unwrap_err(),
        "action is preflight, export, proof or comments, not \"ship\"."
    );
}

#[test]
fn proof_starts_the_next_round() {
    let host = FakeHost::wedding();
    let text = run(&host, args("proof", "Wedding", "")).unwrap();
    insta::assert_snapshot!(text, @r"
    album 1a2b3c4d Wedding
    Proof 2 started: job 8 to C:/Users/me/PixAlbum Exports/Wedding
    Follow it with status wait_s=20.
    ");
    assert_eq!(
        host.delivered.lock().unwrap()[0],
        ("1a2b3c4d".into(), vec![], Some("proof".into()))
    );
    let err = run(&host, args("proof", "Wedding", "1-3")).unwrap_err();
    assert!(err.contains("leave out range"), "{err}");
    let err = run(&host, args("send", "Wedding", "")).unwrap_err();
    assert!(
        err.contains("preflight, export, proof or comments"),
        "{err}"
    );
}

#[test]
fn comments_import_a_client_file() {
    let host = FakeHost::wedding();
    let mut a = args("comments", "Wedding", "");
    a.dest = Some(" D:/Mail/Wedding comments 2.json ".into());
    let text = run(&host, a).unwrap();
    insta::assert_snapshot!(text, @r"
    album 1a2b3c4d Wedding
    Imported 3 comments (3 new) from Asha on proof 2: 1 spread approved, 1 needs changes. view lists the open ones.
    ");
    assert_eq!(
        host.delivered.lock().unwrap()[0],
        (
            "1a2b3c4d".into(),
            vec![],
            Some("D:/Mail/Wedding comments 2.json".into())
        )
    );
    let err = run(&host, args("comments", "Wedding", "")).unwrap_err();
    assert!(err.contains("as dest"), "{err}");
    let mut a = args("comments", "Wedding", "1-3");
    a.dest = Some("c.json".into());
    assert!(run(&host, a).unwrap_err().contains("leave out range"));
    let mut a = args("comments", "Wedding", "");
    a.dest = Some("notes.txt".into());
    assert!(run(&host, a).unwrap_err().contains(".json"));
}
