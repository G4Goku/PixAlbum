use std::sync::LazyLock;

use album_catalog::{NewPhoto, PhotoWriter};
use album_doc::{AlbumSession, History, NewAlbum, Texture, builtin_presets};

use super::*;
use crate::design_ops::parse_op;

/// Eight photos: landscapes, the fourth turned portrait. Returns their ids.
pub(super) fn catalog() -> (Catalog, Vec<u32>) {
    let mut catalog = Catalog::open_in_memory().unwrap();
    let tx = catalog.begin_write().unwrap();
    let mut writer = PhotoWriter::default();
    let ids = (0..8)
        .map(|i| {
            let photo = NewPhoto {
                folder: "D:/Shoot".into(),
                name: format!("IMG_{i}.jpg"),
                fp: format!("fp{i}"),
                format: "jpeg".into(),
                width: 6000,
                height: 4000,
                orientation: if i == 3 { 6 } else { 1 },
                ..NewPhoto::default()
            };
            writer.insert(&tx, &photo).unwrap().unwrap() as u32
        })
        .collect();
    tx.commit().unwrap();
    (catalog, ids)
}

pub(super) fn blank(spreads: u32) -> Album {
    let spec = NewAlbum {
        name: "Anu & Rahul".into(),
        event: "wedding-kerala".into(),
        style: "editorial".into(),
        preset: builtin_presets()
            .iter()
            .find(|p| p.id == "square-12")
            .unwrap()
            .clone(),
        spreads,
    };
    Album::new("a1".into(), spec, 0.0).unwrap()
}

fn ops(lines: &[&str]) -> Vec<DesignOp> {
    lines.iter().map(|l| parse_op(l).unwrap()).collect()
}

/// No thumbnails: designs take the style's colours.
pub(super) fn no_colors() -> SpreadColors {
    SpreadColors::new("no-previews".into())
}

/// The built-in choices only.
pub(super) fn choices(colors: &SpreadColors) -> Choices<'_> {
    static LOOKS: LazyLock<Looks> = LazyLock::new(Looks::builtin);
    static FONTS: LazyLock<CustomFonts> = LazyLock::new(CustomFonts::bundled);
    Choices {
        saved: &[],
        looks: &LOOKS,
        fonts: &FONTS,
        colors,
    }
}

pub(super) fn run(catalog: &Catalog, album: &Album, lines: &[&str]) -> Designed {
    design_edits(catalog, album, &choices(&no_colors()), &ops(lines), true).unwrap_or_else(|f| {
        panic!("op {}: {}", f.index, f.error);
    })
}

pub(super) fn failed(
    catalog: &Catalog,
    album: &Album,
    lines: &[&str],
    confirm: bool,
) -> (usize, String) {
    let f = design_edits(catalog, album, &choices(&no_colors()), &ops(lines), confirm).unwrap_err();
    (f.index, f.error.to_string())
}

/// Applies the edits as the app does: one undo step.
pub(super) fn applied(album: &Album, designed: &Designed) -> Album {
    let mut session = AlbumSession::new(album.clone(), History::default());
    session
        .edit(&designed.edits, Some(designed.label.clone()), 1.0)
        .unwrap();
    session.album().clone()
}

pub(super) fn photos_of(album: &Album, index: usize) -> Vec<u32> {
    album.spreads[index]
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::Photo(f) => f.photo.as_ref().map(|p| p.id),
            _ => None,
        })
        .collect()
}

/// Spread 2 holds photos 0 and 1, spread 3 photos 2 and 3.
pub(super) fn filled(catalog: &Catalog, ids: &[u32]) -> Album {
    let album = blank(3);
    let add2 = format!("add s2 p{} p{}", ids[0], ids[1]);
    let add3 = format!("add s3 p{} p{}", ids[2], ids[3]);
    let designed = run(catalog, &album, &[&add2, &add3]);
    applied(&album, &designed)
}

#[test]
fn adding_photos_lays_the_spread_out() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    assert_eq!(photos_of(&album, 1).len(), 2);
    assert!(photos_of(&album, 1).contains(&ids[0]));
    let spread = &album.spreads[1];
    assert!(spread.template.is_some(), "laid out with a named layout");
    let trim = album.preset.spread();
    for e in &spread.elements {
        if let Element::Photo(f) = e {
            assert!(f.rect.w > 20.0 && f.rect.x >= -10.0 && f.rect.x + f.rect.w <= trim.w + 10.0);
            assert!(f.photo.as_ref().is_some_and(|p| !p.fp.is_empty()));
        }
    }
    album.check().unwrap();
}

#[test]
fn swap_replace_and_remove_move_photos() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let p = |i: usize| format!("p{}", ids[i]);

    let swapped = applied(
        &album,
        &run(&catalog, &album, &[&format!("swap {} {}", p(0), p(3))]),
    );
    assert!(photos_of(&swapped, 1).contains(&ids[3]));
    assert!(photos_of(&swapped, 2).contains(&ids[0]));
    // The portrait now fills a landscape-ish frame: its crop was worked out again.
    swapped.check().unwrap();

    let replaced = run(&catalog, &album, &[&format!("replace {} {}", p(1), p(5))]);
    assert_eq!(replaced.label, "Replaced a photo");
    let replaced = applied(&album, &replaced);
    assert!(photos_of(&replaced, 1).contains(&ids[5]));
    assert!(!photos_of(&replaced, 1).contains(&ids[1]));

    let removed = applied(
        &album,
        &run(&catalog, &album, &[&format!("remove {}", p(1))]),
    );
    assert_eq!(photos_of(&removed, 1), vec![ids[0]]);
    assert!(removed.spreads[1].template.is_some(), "laid out again");
}

#[test]
fn layout_next_and_prev_step_through_the_ranking() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let first = album.spreads[1].template.clone();
    let next = applied(&album, &run(&catalog, &album, &["layout s2 next"]));
    assert_ne!(next.spreads[1].template, first);
    let back = applied(&next, &run(&catalog, &next, &["layout s2 prev"]));
    assert_eq!(back.spreads[1].template, first);
    let (_, why) = failed(&catalog, &album, &["layout s1 next"], false);
    assert!(why.contains("no photos"), "{why}");
}

#[test]
fn text_adds_changes_and_removes_a_title() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let titled = applied(&album, &run(&catalog, &album, &["text s1 \"Anu & Rahul\""]));
    let texts = |a: &Album| -> Vec<String> {
        a.spreads[0]
            .elements
            .iter()
            .filter_map(|e| match e {
                Element::Text(t) => Some(t.text.clone()),
                _ => None,
            })
            .collect()
    };
    assert_eq!(texts(&titled), vec!["Anu & Rahul".to_string()]);
    let changed = applied(&titled, &run(&catalog, &titled, &["text s1 \"Our day\""]));
    assert_eq!(texts(&changed), vec!["Our day".to_string()]);
    let gone = applied(&changed, &run(&catalog, &changed, &["text s1 \"\""]));
    assert!(texts(&gone).is_empty());
    let (_, why) = failed(&catalog, &album, &["text s2 \"Hello\""], false);
    assert!(why.contains("no text box"), "{why}");
}

#[test]
fn backgrounds_moves_inserts_deletes_and_style() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let order = |a: &Album| a.spreads.iter().map(|s| s.id).collect::<Vec<_>>();
    let before = order(&album);

    // Numbers are positions when each op runs: after the move, s1 is the old spread 3.
    let designed = run(
        &catalog,
        &album,
        &["move s3 1", "background s1 linen #3B0F1A", "insert 2"],
    );
    assert_eq!(designed.label, "Made 3 changes");
    let after = applied(&album, &designed);
    assert_eq!(after.spreads[0].id, before[2]);
    assert_eq!(
        after.spreads[0].background,
        Background::Texture {
            texture: Texture::Linen,
            color: "#3B0F1A".into(),
            ink: "#2C0B14".into(),
            scale: 1.0
        }
    );
    assert_eq!(after.spreads.len(), 4);
    assert!(after.spreads[1].elements.is_empty(), "a blank spread at 2");
    // Touched spreads come back in album order: the moved one and the new one.
    assert_eq!(
        designed.spreads,
        vec![after.spreads[0].id, after.spreads[1].id]
    );

    let (index, why) = failed(&catalog, &album, &["delete s1"], false);
    assert_eq!(index, 0);
    assert!(why.contains("confirm=true"), "{why}");
    let deleted = applied(&album, &run(&catalog, &album, &["delete s1 s3"]));
    assert_eq!(order(&deleted), vec![before[1]]);

    let styled = applied(&album, &run(&catalog, &album, &["style royal-heritage"]));
    assert_eq!(styled.style, "royal-heritage");
    assert!(failed(&catalog, &album, &["style no-such-style"], false).0 == 0);
}

#[test]
fn all_or_nothing_with_the_failing_op_named() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let ok = format!("swap p{} p{}", ids[0], ids[2]);
    let (index, why) = failed(&catalog, &album, &[&ok, "background s9 #000000"], true);
    assert_eq!(index, 1);
    assert_eq!(why, "No spread 9: the album has 3.");
    let (_, why) = failed(&catalog, &album, &["replace p0099 p0001"], true);
    assert_eq!(why, "p0099 is not in the album.");
    let (_, why) = failed(
        &catalog,
        &album,
        &[&format!("replace p{} p0099", ids[0])],
        true,
    );
    assert_eq!(why, "p0099 is not in this project.");
    let (_, why) = failed(&catalog, &album, &["undo"], true);
    assert!(why.contains("alone"), "{why}");
}

#[test]
fn one_undo_step_gives_the_album_back() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let swap = format!("swap p{} p{}", ids[0], ids[3]);
    let designed = run(
        &catalog,
        &album,
        &[
            &swap,
            "layout s2 next",
            "text s1 Title",
            "move s1 3",
            "insert 1",
        ],
    );
    let mut session = AlbumSession::new(album.clone(), History::default());
    let label = session
        .edit(&designed.edits, Some(designed.label.clone()), 1.0)
        .unwrap();
    assert_eq!(label.as_deref(), Some("Made 5 changes"));
    assert_eq!(
        session.undo(2.0).unwrap().as_deref(),
        Some("Made 5 changes")
    );
    assert_eq!(session.album().spreads, album.spreads);
    assert!(session.undo_label().is_none(), "a single step");
}
