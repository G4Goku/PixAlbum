use album_doc::testkit::renamed_font;
use album_jobs::{JobKind, JobProgress};

use super::*;
use crate::fake::FakeHost;

fn tools(host: &Arc<FakeHost>) -> Tools {
    Tools::new(Arc::clone(host) as Arc<dyn Host>)
}

async fn photos(tools: &Tools, args: PhotosArgs) -> Result<String, String> {
    tools.photos(Parameters(args)).await
}

async fn mark(tools: &Tools, args: MarkArgs) -> Result<String, String> {
    tools.mark(Parameters(args)).await
}

fn ids(list: &[&str]) -> Option<Vec<String>> {
    Some(list.iter().map(|s| s.to_string()).collect())
}

/// Responses are checked against their token budget (about 4 characters a token).
fn tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

#[tokio::test]
async fn status_with_and_without_a_project() {
    let host = FakeHost::wedding();
    host.jobs.lock().unwrap().push(JobProgress {
        id: 1,
        kind: JobKind::Previews,
        state: JobState::Running,
        done: 2,
        total: 5,
        message: "Making previews".into(),
    });
    let text = tools(&host)
        .status(Parameters(StatusArgs::default()))
        .await
        .unwrap()
        .replace(super::VERSION, "x.y.z");
    insta::assert_snapshot!(text, @r"
    PixAlbum x.y.z · project Wedding
    photos 5 · picks 1 · rejects 1 · rated 2 · labelled 1 · without preview 5
    checked 0/5
    job previews running 2/5: Making previews
    ");
    assert!(tokens(&text) <= 150);
    let root = host
        .project
        .as_ref()
        .unwrap()
        .catalog
        .parent()
        .unwrap()
        .to_owned();
    std::fs::create_dir_all(root.join("looks")).unwrap();
    let cube = format!("LUT_3D_SIZE 2\n{}", "0.5 0.5 0.5\n".repeat(8));
    for id in ["night", "film-400"] {
        std::fs::write(root.join(format!("looks/{id}.cube")), &cube).unwrap();
    }
    let text = tools(&host)
        .status(Parameters(StatusArgs::default()))
        .await
        .unwrap();
    assert!(text.ends_with("\nproject looks: film-400 night"), "{text}");

    std::fs::create_dir_all(root.join("fonts")).unwrap();
    let assets = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts/");
    let lora = std::fs::read(format!("{assets}lora/Lora-Regular.ttf")).unwrap();
    for i in 1..=22 {
        let name = format!("Nila {i:02}");
        let font = renamed_font(&lora, &name, "Regular", (false, false));
        std::fs::write(root.join(format!("fonts/nila-{i}.ttf")), font).unwrap();
    }
    let text = tools(&host)
        .status(Parameters(StatusArgs::default()))
        .await
        .unwrap();
    assert!(text.contains("\nown fonts: Nila 01, Nila 02, "), "{text}");
    assert!(text.ends_with("Nila 20, +2 more"), "{text}");

    let none = tools(&FakeHost::empty())
        .status(Parameters(StatusArgs { wait_s: Some(5) }))
        .await
        .unwrap()
        .replace(super::VERSION, "x.y.z");
    assert_eq!(
        none,
        "PixAlbum x.y.z\nNo project open: open one in PixAlbum."
    );
}

#[tokio::test]
async fn photos_default_table() {
    let host = FakeHost::wedding();
    let text = photos(&tools(&host), PhotosArgs::default()).await.unwrap();
    insta::assert_snapshot!(text, @r"
    id|name|time|rating|flag|label
    p0001|DSC_0001.jpg|15:00:00|0||
    p0004|IMG_0001.jpg|15:01:30|5||green
    p0002|DSC_0002.jpg|15:03:00|3|pick|
    p0003|DSC_0003.jpg|15:06:00|0|reject|
    p0005|scan.jpg||0||
    1-5 of 5
    ");
}

#[tokio::test]
async fn photos_filter_fields_sort_and_pages() {
    let host = FakeHost::wedding();
    let tools = tools(&host);
    let first = photos(
        &tools,
        PhotosArgs {
            filter: Some("camera:nikon".into()),
            fields: Some("id,date,camera,size,keywords".into()),
            sort: Some("-time".into()),
            limit: Some(2),
            ..PhotosArgs::default()
        },
    )
    .await
    .unwrap();
    insta::assert_snapshot!(first, @r"
    id|date|camera|size|keywords
    p0003|2026-12-20|NIKON Z 6|4000x6000|
    p0002|2026-12-20|NIKON Z 6|6000x4000|Bride
    1-2 of 3 · next=c2
    ");
    let rest = photos(
        &tools,
        PhotosArgs {
            filter: Some("camera:nikon".into()),
            fields: Some("id".into()),
            sort: Some("-time".into()),
            limit: Some(2),
            cursor: Some("c2".into()),
        },
    )
    .await
    .unwrap();
    assert_eq!(rest, "id\np0001\n3-3 of 3");
}

#[tokio::test]
async fn photos_explain_bad_arguments() {
    let host = FakeHost::wedding();
    let tools = tools(&host);
    let bad = |args: PhotosArgs| photos(&tools, args);
    let filter = bad(PhotosArgs {
        filter: Some("rating>>3".into()),
        ..PhotosArgs::default()
    })
    .await
    .unwrap_err();
    assert!(filter.starts_with("Filter:"), "{filter}");
    let field = bad(PhotosArgs {
        fields: Some("faces".into()),
        ..PhotosArgs::default()
    })
    .await
    .unwrap_err();
    assert!(field.starts_with("Unknown field"), "{field}");

    let none = photos(&super::Tools::new(FakeHost::empty()), PhotosArgs::default())
        .await
        .unwrap_err();
    assert_eq!(none, "No project open: open one in PixAlbum first.");
}

#[tokio::test]
async fn mark_by_ids_and_by_filter() {
    let host = FakeHost::wedding();
    let tools = tools(&host);
    let text = mark(
        &tools,
        MarkArgs {
            ids: ids(&["p0001 p0002", "p0099"]),
            flag: Some("pick".into()),
            ..MarkArgs::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(
        text,
        "Picked 2 photos (1 changed; the rest already were)\nNot in this project: p0099"
    );
    assert_eq!(
        *host.marked.lock().unwrap(),
        [vec![1, 2]],
        "unknown ids are not sent"
    );

    let text = mark(
        &tools,
        MarkArgs {
            filter: Some("flag:pick".into()),
            rating: Some(4),
            label: Some("Red".into()),
            ..MarkArgs::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(text, "Marked 2 photos: 4 stars, red");
    let picks = photos(
        &tools,
        PhotosArgs {
            filter: Some("rating=4 and label:red".into()),
            fields: Some("id".into()),
            ..PhotosArgs::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(picks, "id\np0001\np0002\n1-2 of 2");

    let again = mark(
        &tools,
        MarkArgs {
            ids: ids(&["p0001"]),
            rating: Some(4),
            ..MarkArgs::default()
        },
    )
    .await
    .unwrap();
    assert!(
        again.ends_with(": nothing changed, they already were"),
        "{again}"
    );

    let undo = mark(
        &tools,
        MarkArgs {
            undo: Some(true),
            ..MarkArgs::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(undo, "Nothing to undo");
}

#[tokio::test]
async fn mark_refuses_unclear_requests() {
    let host = FakeHost::wedding();
    let tools = tools(&host);
    let refuse = |args: MarkArgs| mark(&tools, args);
    let both = refuse(MarkArgs {
        ids: ids(&["p0001"]),
        filter: Some("rating>=1".into()),
        rating: Some(2),
        ..MarkArgs::default()
    })
    .await
    .unwrap_err();
    assert_eq!(both, "Give ids or where, not both.");
    let which = refuse(MarkArgs {
        rating: Some(2),
        ..MarkArgs::default()
    })
    .await
    .unwrap_err();
    assert_eq!(which, "Say which photos: ids, or where with a filter.");
    let what = refuse(MarkArgs {
        ids: ids(&["p0001"]),
        ..MarkArgs::default()
    })
    .await
    .unwrap_err();
    assert!(what.starts_with("Say what to change"), "{what}");
    let flag = refuse(MarkArgs {
        ids: ids(&["p0001"]),
        flag: Some("maybe".into()),
        ..MarkArgs::default()
    })
    .await
    .unwrap_err();
    assert!(flag.starts_with("Unknown flag"), "{flag}");
    let nothing = mark(
        &tools,
        MarkArgs {
            filter: Some("name:nope*".into()),
            rating: Some(1),
            ..MarkArgs::default()
        },
    )
    .await
    .unwrap();
    assert_eq!(nothing, "No photos to mark; nothing changed.");
    assert!(host.marked.lock().unwrap().is_empty());
}

#[test]
fn tool_definitions_stay_small() {
    let tools = Tools::lean_router().list_all();
    let mut names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "build", "deliver", "edit", "mark", "photos", "status", "view"
        ]
    );
    let json = serde_json::to_string(&tools).unwrap();
    // mcp-design.md: all seven definitions together about 1,150 tokens (most of it schema).
    assert!(tokens(&json) <= 1_150, "{} tokens: {json}", tokens(&json));
}
