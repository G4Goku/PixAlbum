use album_doc::testkit::renamed_font;
use std::sync::Arc;

use super::*;
use crate::fake::FakeHost;

fn tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

fn catalog(host: &FakeHost) -> Catalog {
    Catalog::open(&host.project.as_ref().unwrap().catalog).unwrap()
}

/// A new album of the wedding's photos that are not rejected (p0001, p0002, p0004, p0005); the
/// title spread gets the album name and the day of the first photo.
fn new_args() -> BuildArgs {
    BuildArgs {
        new: Some("Anu & Rahul".into()),
        preset: Some("square-12".into()),
        style: Some("royal-heritage".into()),
        event: Some("wedding-kerala".into()),
        photos: Some("not_rejected".into()),
        ..BuildArgs::default()
    }
}

fn built(host: &Arc<FakeHost>) -> String {
    build(host.as_ref(), &catalog(host), new_args()).unwrap()
}

fn edit_ops(host: &Arc<FakeHost>, ops: &[&str], confirm: bool) -> Result<String, String> {
    edit(
        host.as_ref(),
        EditArgs {
            album: None,
            ops: ops.iter().map(|s| s.to_string()).collect(),
            confirm: Some(confirm),
        },
    )
}

#[test]
fn builds_a_new_album_and_opens_it() {
    let host = FakeHost::wedding();
    let text = built(&host);
    insta::assert_snapshot!(text, @r#"
    album b1 Anu & Rahul · square-12 · royal-heritage · 3 spreads · 3 photos
    s1 title "Anu & Rahul" "20 December 2026"
    s2 Getting ready: p0002
    s3 p0001 p0004
    creative: 1 of 3 spreads are album designs
    built from every photo not rejected (no picks matched)
    left out: 0 no room, 1 too small to print
    low ppi: 1 photo below the print dpi (deliver lists them)
    Built the album · made and opened in the app; undo takes the build back
    "#);
    assert_eq!(host.open.lock().unwrap().as_deref(), Some("b1"));
    let designs = host.designs.lock().unwrap();
    assert_eq!(designs[0].undo_label(), Some("Built the album"));
}

#[test]
fn new_albums_need_known_ids_and_a_build_that_works() {
    let host = FakeHost::wedding();
    let catalog = catalog(&host);
    let mut args = new_args();
    args.preset = Some("huge".into());
    let why = build(host.as_ref(), &catalog, args).unwrap_err();
    assert!(
        why.starts_with("Give preset, one of: square-6, square-8"),
        "{why}"
    );

    let mut args = new_args();
    args.style = Some("collage".into());
    let why = build(host.as_ref(), &catalog, args).unwrap_err();
    assert!(
        why.contains("royal-heritage") && !why.contains("collage"),
        "{why}"
    );

    // Every wrong id in one reply; a near event lists its matches only.
    let mut args = new_args();
    args.preset = None;
    args.style = Some("royal".into());
    args.event = Some("wedding".into());
    let why = build(host.as_ref(), &catalog, args).unwrap_err();
    assert!(why.starts_with("Give preset, one of:"), "{why}");
    assert!(why.contains("Give style, one of:"), "{why}");
    assert!(why.contains("No event \"wedding\": wedding-"), "{why}");
    assert!(!why.contains("birthday"), "{why}");

    let mut args = new_args();
    args.blueprint = Some("nope".into());
    let why = build(host.as_ref(), &catalog, args).unwrap_err();
    assert!(why.contains("kerala-hindu-wedding"), "{why}");

    // No photo has five stars: refused before any album is made.
    let mut args = new_args();
    args.stars = Some(5);
    args.photos = Some("picks".into());
    let why = build(host.as_ref(), &catalog, args).unwrap_err();
    assert!(why.starts_with("No picks match"), "{why}");
    assert!(host.designs.lock().unwrap().is_empty());
}

#[test]
fn a_rebuild_over_photos_needs_confirm() {
    let host = FakeHost::wedding();
    let first = BuildArgs {
        title: Some("Our day".into()),
        subtitle: Some("Kochi".into()),
        ..new_args()
    };
    build(host.as_ref(), &catalog(&host), first).unwrap();
    let again = BuildArgs {
        photos: Some("not_rejected".into()),
        ..BuildArgs::default()
    };
    let why = build(host.as_ref(), &catalog(&host), again).unwrap_err();
    assert!(why.contains("confirm=true"), "{why}");
    let text = build(
        host.as_ref(),
        &catalog(&host),
        BuildArgs {
            photos: Some("not_rejected".into()),
            confirm: Some(true),
            seed: Some(2),
            ..BuildArgs::default()
        },
    )
    .unwrap();
    assert!(text.ends_with("\nRebuilt the spreads"), "{text}");
    // A rebuild keeps the title spread's words, as the app's Rebuild does.
    assert!(
        text.contains("\ns1 title \"Our day\" \"Kochi\"\n"),
        "{text}"
    );
}

#[test]
fn edits_answer_with_the_spreads_they_touched() {
    let host = FakeHost::wedding();
    built(&host);
    let text = edit_ops(&host, &["swap p0001 p0002", "background s2 #112233"], false).unwrap();
    insta::assert_snapshot!(text, @"
    Made 2 changes
    s2 Getting ready: p0001
    s3 p0002 p0004
    ");
    assert!(tokens(&text) <= 40);

    let undone = edit_ops(&host, &["undo"], false).unwrap();
    insta::assert_snapshot!(undone, @"
    Undone: Made 2 changes
    album b1 Anu & Rahul · square-12 · royal-heritage · 3 spreads · 3 photos
    ");
    assert!(
        edit_ops(&host, &["redo"], false)
            .unwrap()
            .starts_with("Redone: Made 2 changes")
    );
}

#[test]
fn a_bad_op_changes_nothing_and_says_which() {
    let host = FakeHost::wedding();
    built(&host);
    let why = edit_ops(&host, &["swap p0001 p0002", "background s9 #000000"], false).unwrap_err();
    assert_eq!(
        why,
        "op 2 \"background s9 #000000\": No spread 9: the album has 3. Nothing changed."
    );
    let unread = edit_ops(&host, &["spin s1"], false).unwrap_err();
    assert!(
        unread.starts_with("op 1 \"spin s1\": Cannot read the op"),
        "{unread}"
    );
    assert!(unread.ends_with(OPS_HELP));
    // A known verb gets back its own help lines, not the whole help.
    let wrong = edit_ops(&host, &["ornament s1 dragon"], false).unwrap_err();
    assert!(wrong.contains("lotus-mandala"), "{wrong}");
    assert!(
        wrong.contains("\nsN = spread") && wrong.contains("\nornament s3"),
        "{wrong}"
    );
    assert!(!wrong.contains("swap p12"), "{wrong}");
    assert!(wrong.len() / 4 < 160, "{} tokens", wrong.len() / 4);
    let frames = edit_ops(&host, &["frames s1 brush 3"], false).unwrap_err();
    assert!(frames.contains("\nframes s3 border"), "{frames}");
    let deleting = edit_ops(&host, &["delete s2"], false).unwrap_err();
    assert!(deleting.contains("confirm=true"), "{deleting}");
    assert!(edit_ops(&host, &["undo", "redo"], false).is_err());
    assert_eq!(edit_ops(&host, &["help"], false).unwrap(), OPS_HELP);
    // Only the build is in the undo history.
    let designs = host.designs.lock().unwrap();
    assert_eq!(designs[0].undo_label(), Some("Built the album"));
}

#[test]
fn edits_need_an_album() {
    let host = FakeHost::empty();
    assert!(
        edit_ops(&host, &["insert 1"], false)
            .unwrap_err()
            .contains("No project open")
    );
}

#[test]
fn designs_and_words_are_taken_and_a_wrong_choice_is_named() {
    let host = FakeHost::wedding();
    let with = |designs: &str| BuildArgs {
        designs: Some(designs.into()),
        words: Some(true),
        ..new_args()
    };
    let err = build(host.as_ref(), &catalog(&host), with("fancy")).unwrap_err();
    assert!(err.contains("creative, mixed or simple"), "{err}");
    let simple = build(host.as_ref(), &catalog(&host), with("simple")).unwrap();
    assert!(!simple.contains("album designs"), "{simple}");
}

#[test]
fn the_notes_count_extra_burst_shots_left_out() {
    let summary = BuildSummary {
        photos: 40,
        picks: true,
        chapters: Vec::new(),
        spreads: 6,
        no_room: 0,
        too_small: 0,
        extras: 3,
        low_ppi: 0,
        first_day: None,
        mix: Mix::Simple,
        designs: 0,
    };
    assert_eq!(
        notes(&summary),
        "\nleft out: 0 no room, 0 too small to print, 3 extra burst shots"
    );
}

#[test]
fn a_project_look_is_taken_and_an_unknown_one_lists_them_all() {
    let host = FakeHost::wedding();
    built(&host);
    let root = host
        .project
        .as_ref()
        .unwrap()
        .catalog
        .parent()
        .unwrap()
        .to_owned();
    std::fs::create_dir_all(root.join("looks")).unwrap();
    let cube = format!(
        "TITLE \"Night\"\nLUT_3D_SIZE 2\n{}",
        "0.5 0.5 0.5\n".repeat(8)
    );
    std::fs::write(root.join("looks/night.cube"), cube).unwrap();
    let out = edit_ops(&host, &["adjust s2 look=night amount=60"], false).unwrap();
    assert!(out.starts_with("Adjusted the photos of spread 2"), "{out}");
    let e = edit_ops(&host, &["adjust s2 look=teal"], false).unwrap_err();
    assert!(e.contains("sepia, night, or none."), "{e}");
}

#[test]
fn text_takes_the_users_own_fonts() {
    let host = FakeHost::wedding();
    built(&host);
    let root = host
        .project
        .as_ref()
        .unwrap()
        .catalog
        .parent()
        .unwrap()
        .to_owned();
    std::fs::create_dir_all(root.join("fonts")).unwrap();
    let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/");
    let lora = std::fs::read(format!("{assets}lora/Lora-Regular.ttf")).unwrap();
    let font = renamed_font(&lora, "Nila Script", "Regular", (false, false));
    std::fs::write(root.join("fonts/nila.ttf"), font).unwrap();
    let op = "text s2 add \"Our day\" at=bottom on=photos font=\"Nila Script\"";
    edit_ops(&host, &[op], false).unwrap();
    let e = edit_ops(&host, &["text s2 font=Gone"], false).unwrap_err();
    assert!(e.contains("Lora") && e.contains("Nila Script"), "{e}");
}
