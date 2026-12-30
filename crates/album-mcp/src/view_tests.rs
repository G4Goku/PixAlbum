use album_catalog::Catalog;

use super::*;
use crate::design::{BuildArgs, EditArgs, build, edit};
use crate::fake::FakeHost;

fn catalog(host: &FakeHost) -> Catalog {
    Catalog::open(&host.project.as_ref().unwrap().catalog).unwrap()
}

/// A 12 × 12 album "Anu & Rahul" built from the wedding photos, then closed in the app.
fn with_album() -> std::sync::Arc<FakeHost> {
    let host = FakeHost::wedding();
    let args = BuildArgs {
        new: Some("Anu & Rahul".into()),
        preset: Some("square-12".into()),
        style: Some("editorial".into()),
        photos: Some("not_rejected".into()),
        ..BuildArgs::default()
    };
    build(host.as_ref(), &catalog(&host), args).unwrap();
    *host.open.lock().unwrap() = None;
    host
}

fn args(album: Option<&str>, spreads: Option<&str>, mode: Option<&str>) -> ViewArgs {
    ViewArgs {
        album: album.map(str::to_owned),
        spreads: spreads.map(str::to_owned),
        mode: mode.map(str::to_owned),
        ..ViewArgs::default()
    }
}

fn outline_of(host: &FakeHost, args: ViewArgs) -> Result<String, String> {
    match view(host, None, args)? {
        Viewed::Outline(text) => Ok(text),
        other => panic!("not an outline: {other:?}"),
    }
}

fn outline_with(host: &FakeHost, catalog: &Catalog, args: ViewArgs) -> Result<String, String> {
    assert!(args.needs_catalog());
    match view(host, Some(catalog), args)? {
        Viewed::Outline(text) => Ok(text),
        other => panic!("not text: {other:?}"),
    }
}

fn legend_of(viewed: Viewed) -> String {
    match viewed {
        Viewed::Sheet { jpeg, legend } => {
            assert_eq!(&jpeg[..2], &[0xFF, 0xD8]);
            legend
        }
        other => panic!("not a sheet: {other:?}"),
    }
}

#[test]
fn outlines_an_album_without_opening_it() {
    let host = with_album();
    let text = outline_of(&host, args(Some("Anu & Rahul"), Some("2"), None)).unwrap();
    assert!(
        text.starts_with("album b1 Anu & Rahul · square-12 · editorial · "),
        "{text}"
    );
    assert_eq!(text.lines().count(), 2);
    assert!(text.lines().nth(1).unwrap().starts_with("s2 "), "{text}");
    assert!(host.open.lock().unwrap().is_none(), "view does not open it");

    let why = outline_of(&host, args(None, Some("9"), None)).unwrap_err();
    assert!(why.contains("Spreads are 1 to"), "{why}");
    let why = outline_of(&host, args(Some("Reception"), None, None)).unwrap_err();
    assert!(why.starts_with("No album \"Reception\""), "{why}");
    let why = view(host.as_ref(), None, args(None, None, Some("film"))).unwrap_err();
    assert_eq!(
        why,
        "mode is outline, check, sheet, overview, layouts or designs, not \"film\"."
    );
}

#[test]
fn outline_ends_with_the_client_answers() {
    let host = with_album();
    let notes = vec![
        crate::host::Note {
            spread: 2,
            photo: Some(3),
            text: "Brighter, please".into(),
            changed: false,
        },
        crate::host::Note {
            spread: 0,
            photo: None,
            text: "Love the cover".into(),
            changed: true,
        },
    ];
    *host.client.lock().unwrap() = crate::host::ClientNotes {
        proof: 1,
        pages: vec![
            (0, crate::host::PageMark::Waiting),
            (1, crate::host::PageMark::Approved),
            (2, crate::host::PageMark::Changes),
        ],
        album: None,
        notes,
    };
    let text = outline_of(&host, args(None, Some("2"), None)).unwrap();
    assert!(
        text.ends_with(
            "\nclient proof 1: changes s2\nclient comments open 1:\ns2 p0003: Brighter, please"
        ),
        "{text}"
    );
    let all = outline_of(&host, args(None, None, None)).unwrap();
    assert!(
        all.ends_with(
            "client comments open 2:\ncover [changed since the proof]: Love the cover\ns2 p0003: Brighter, please"
        ),
        "{all}"
    );
}

#[test]
fn lists_the_layouts_one_spread_could_take() {
    let host = with_album();
    let catalog = catalog(&host);
    let viewed = view(
        host.as_ref(),
        Some(&catalog),
        args(None, Some("2"), Some("layouts")),
    );
    let Ok(Viewed::Outline(text)) = viewed else {
        panic!("not a listing: {viewed:?}");
    };
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("s2 · "), "{text}");
    assert!(lines[0].contains(" photos · now "), "{text}");
    assert!((4..=11).contains(&lines.len()), "{text}");
    assert!(lines[lines.len() - 2].starts_with("Key: H hero"), "{text}");
    for row in &lines[1..lines.len() - 2] {
        let mut words = row.split(' ');
        let id = words.next().unwrap();
        let score: f64 = words.next().unwrap().parse().unwrap();
        assert!(!id.is_empty() && (0.0..=100.0).contains(&score), "{row}");
        assert!(
            row.contains("row(") || row.contains("col(") || row.contains('|'),
            "{row}"
        );
    }
    assert_eq!(lines.last(), Some(&"Apply: edit ops=[\"layout s2 <id>\"]"));
    assert!(
        text.len().div_ceil(4) <= 250,
        "{} tokens",
        text.len().div_ceil(4)
    );
    assert!(host.open.lock().unwrap().is_none(), "view does not open it");

    let why = view(
        host.as_ref(),
        Some(&catalog),
        args(None, Some("1-2"), Some("layouts")),
    );
    assert_eq!(
        why.unwrap_err(),
        "mode=layouts is for one spread: spreads=3."
    );
    let why = view(
        host.as_ref(),
        Some(&catalog),
        args(None, None, Some("layouts")),
    );
    assert_eq!(
        why.unwrap_err(),
        "mode=layouts is for one spread: spreads=3."
    );
}

#[test]
fn lists_the_designs_one_spread_could_take() {
    let host = with_album();
    let catalog = catalog(&host);
    let listing = |mode: &str| outline_with(&host, &catalog, args(None, Some("2"), Some(mode)));
    let text = listing("designs").unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("s2 · "), "{text}");
    assert!(lines[0].contains(" designs"), "{text}");
    assert_eq!(lines.last(), Some(&"Apply: edit ops=[\"layout s2 <id>\"]"));
    let rows = &lines[1..lines.len() - 2];
    assert!((1..=8).contains(&rows.len()), "{text}");
    assert!(text.len().div_ceil(4) <= 250, "{text}");
    let photos: usize = lines[0].split(' ').nth(2).unwrap().parse().unwrap();
    for row in rows {
        let id = row.split(' ').next().unwrap();
        let d = album_library::design(id).unwrap();
        assert_eq!(d.photos, photos, "{row}: no empty frame, no photo dropped");
        assert!(!d.has_words(), "{row}: words only when asked");
        let done = edit(
            host.as_ref(),
            EditArgs {
                ops: vec![format!("layout s2 {id}")],
                ..EditArgs::default()
            },
        );
        assert!(done.is_ok(), "{row}: {done:?}");
    }
    let idea = album_library::design(rows[0].split(' ').next().unwrap())
        .unwrap()
        .patterns[0]
        .clone();
    let some = listing(&format!("designs {idea}")).unwrap();
    for row in some.lines().skip(1).filter(|l| !l.starts_with(['I', 'A'])) {
        assert!(row.contains(&idea), "{idea}: {row}");
    }
    let count = |text: &str| -> usize {
        let first = text.lines().next().unwrap();
        let words: Vec<&str> = first.split(' ').collect();
        let at = words.iter().position(|w| w.starts_with("designs")).unwrap();
        words[at - 1].parse().unwrap()
    };
    assert!(count(&some) <= count(&text));
    assert!(count(&listing("designs words").unwrap()) > count(&text));
    assert_eq!(count(&listing("designs no-such-idea").unwrap()), 0);

    let why = outline_with(&host, &catalog, args(None, None, Some("designs"))).unwrap_err();
    assert_eq!(
        why,
        "mode=designs needs spreads, at most 12: spreads=3 or 3,7,9."
    );
    let several = outline_with(&host, &catalog, args(None, Some("1-2"), Some("designs"))).unwrap();
    let lines: Vec<&str> = several.lines().collect();
    assert!(
        lines[0].starts_with("s1 · no photos to choose by"),
        "{several}"
    );
    assert!(lines[1].starts_with("s2 · "), "{several}");
    assert!(
        lines.len() <= 2 + 3 + 1,
        "three each, then how to apply: {several}"
    );
    assert!(
        listing("designsx")
            .unwrap_err()
            .starts_with("mode is outline")
    );
}

#[test]
fn checks_name_the_spreads_to_look_at() {
    let host = with_album();
    let catalog = catalog(&host);
    let check = |spreads| outline_with(&host, &catalog, args(None, spreads, Some("check")));
    let ops = |ops: &[&str]| {
        edit(
            host.as_ref(),
            EditArgs {
                ops: ops.iter().map(|o| (*o).to_owned()).collect(),
                ..EditArgs::default()
            },
        )
        .unwrap()
    };
    let photo = {
        let album = host.album("b1").unwrap();
        let of = |e: &album_doc::Element| match e {
            album_doc::Element::Photo(f) => f.photo.as_ref().map(|p| p.id),
            _ => None,
        };
        album.spreads[1].elements.iter().find_map(of).unwrap()
    };
    ops(&[&format!("crop p{photo} 2 0.5 0.5")]);
    let text = check(None).unwrap();
    assert!(text.starts_with("check Anu & Rahul · "), "{text}");
    let row = text.lines().find(|l| l.starts_with("s2 ")).unwrap();
    assert!(row.contains(" shows ") && row.contains(" %"), "{row}");
    let look = text.lines().last().unwrap();
    assert!(look.starts_with("Look: view mode=sheet spreads="), "{look}");
    assert!(check(Some("1")).unwrap().ends_with("nothing stands out"));
}

#[test]
fn a_sheet_of_spreads_says_what_it_holds_and_what_is_next() {
    let host = with_album();
    let ops = vec!["insert 2".into(); 4];
    edit(
        host.as_ref(),
        EditArgs {
            ops,
            ..EditArgs::default()
        },
    )
    .unwrap();
    let total = host.album("b1").unwrap().spreads.len();
    assert!(total > 4, "{total} spreads");

    let viewed = view(host.as_ref(), None, args(None, None, Some("sheet"))).unwrap();
    let legend = legend_of(viewed);
    assert_eq!(
        legend,
        format!(
            "Anu & Rahul spreads 1-4 of {total} · 1024×600 px · tags: pN photo, tN text box, empty frame · more: spreads=5-{total}"
        )
    );
    let viewed = view(host.as_ref(), None, args(None, Some("2,4"), Some("sheet"))).unwrap();
    assert_eq!(
        legend_of(viewed),
        format!(
            "Anu & Rahul spreads 2,4 of {total} · 1024×600 px · tags: pN photo, tN text box, empty frame"
        )
    );
    *host.soft.lock().unwrap() = 2;
    let viewed = view(host.as_ref(), None, args(None, Some("1"), Some("sheet"))).unwrap();
    assert!(
        legend_of(viewed).ends_with("empty frame · 2 red: under 200 PPI, as preflight warns"),
        "the soft photos are named"
    );
    *host.soft.lock().unwrap() = 0;
    let viewed = view(host.as_ref(), None, args(None, None, Some("overview"))).unwrap();
    assert!(
        legend_of(viewed).contains(" px · overview, numbers only · more: spreads=5-"),
        "an overview"
    );
    let sheets = host.sheets.lock().unwrap();
    let SheetOf::Spreads {
        spreads,
        album,
        overview,
    } = &sheets[1].0
    else {
        panic!("{:?}", sheets[1]);
    };
    assert_eq!(
        (spreads.as_slice(), album.id.as_str(), *overview),
        ([1, 3].as_slice(), "b1", false)
    );
    assert_eq!(sheets[1].1, 1024);
    assert!(matches!(
        sheets[3].0,
        SheetOf::Spreads { overview: true, .. }
    ));
}

#[test]
fn a_sheet_of_photos_from_a_filter() {
    let host = with_album();
    let catalog = catalog(&host);
    let photos = |filter: &str, spreads: Option<&str>| {
        let args = ViewArgs {
            filter: Some(filter.into()),
            spreads: spreads.map(str::to_owned),
            width: Some(1568),
            ..ViewArgs::default()
        };
        view(host.as_ref(), Some(&catalog), args)
    };
    let legend = legend_of(photos("rating>=3", None).unwrap());
    assert_eq!(
        legend,
        "photos 1-2 of 2 where rating>=3, by time · 1568×600 px · tags are photo ids"
    );
    assert_eq!(
        host.sheets.lock().unwrap()[0],
        (
            SheetOf::Photos(vec![(4, "f4".into()), (2, "f2".into())]),
            1568
        )
    );
    let legend = legend_of(photos("rating>=3", Some("2")).unwrap());
    assert!(legend.starts_with("photos 2 of 2 where"), "{legend}");

    let why = photos("rating>=3", Some("5")).unwrap_err();
    assert_eq!(why, "Photos are 1 to 2; 5 is not one.");
    let why = photos("keyword:cake", None).unwrap_err();
    assert_eq!(why, "No photos match \"keyword:cake\".");
}

#[test]
fn the_legend_says_when_previews_are_still_coming() {
    let drawn = Sheet {
        jpeg: Vec::new(),
        width: 1024,
        height: 600,
        shown: 2,
        missing: 1,
        soft: 0,
    };
    let of = "of 2 where flag:pick, by time";
    assert_eq!(
        legend("photos", of, &[1, 2], &drawn, "tags are photo ids"),
        "photos 1-2 of 2 where flag:pick, by time · 1024×600 px · tags are photo ids · 1 photo without a preview yet, left blank: being made, view again shortly"
    );
}

#[test]
fn base64_as_rfc_4648_writes_it() {
    for (plain, coded) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("foobar", "Zm9vYmFy"),
    ] {
        assert_eq!(base64(plain.as_bytes()), coded);
    }
    assert_eq!(base64(&[0xFF, 0xD8, 0xFF]), "/9j/");
}
