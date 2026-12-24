use album_catalog::Catalog;

use super::*;
use crate::design::{BuildArgs, build};
use crate::fake::FakeHost;

fn view_of(host: &FakeHost, album: Option<&str>, spreads: Option<&str>) -> Result<String, String> {
    view(
        host,
        ViewArgs {
            album: album.map(str::to_owned),
            spreads: spreads.map(str::to_owned),
        },
    )
}

#[test]
fn outlines_an_album_without_opening_it() {
    let host = FakeHost::wedding();
    let catalog = Catalog::open(&host.project.as_ref().unwrap().catalog).unwrap();
    let args = BuildArgs {
        new: Some("Anu & Rahul".into()),
        preset: Some("square-12".into()),
        style: Some("editorial".into()),
        photos: Some("not_rejected".into()),
        ..BuildArgs::default()
    };
    build(host.as_ref(), &catalog, args).unwrap();
    *host.open.lock().unwrap() = None;

    let text = view_of(&host, Some("Anu & Rahul"), Some("2")).unwrap();
    assert!(
        text.starts_with("album b1 Anu & Rahul · square-12 · editorial · "),
        "{text}"
    );
    assert_eq!(text.lines().count(), 2);
    assert!(text.lines().nth(1).unwrap().starts_with("s2 "), "{text}");
    assert!(host.open.lock().unwrap().is_none(), "view does not open it");

    let why = view_of(&host, None, Some("9")).unwrap_err();
    assert!(why.contains("Spreads are 1 to"), "{why}");
    let why = view_of(&host, Some("Reception"), None).unwrap_err();
    assert!(why.starts_with("No album \"Reception\""), "{why}");
}
