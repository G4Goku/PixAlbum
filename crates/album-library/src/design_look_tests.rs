//! The creative ops: a spread's photos and hero, crops, the frames' look and text.

use album_doc::{AlbumSession, History, PhotoFrame, Rect, TextBox};
use album_layout::tokens_for;

use super::tests::{applied, blank, catalog, failed, filled, no_colors, photos_of, run};
use super::*;
use crate::design_ops::parse_op;

fn frames(album: &Album, index: usize) -> Vec<&PhotoFrame> {
    album.spreads[index]
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::Photo(f) => Some(f),
            _ => None,
        })
        .collect()
}

fn texts(album: &Album, index: usize) -> Vec<&TextBox> {
    album.spreads[index]
        .elements
        .iter()
        .filter_map(|e| match e {
            Element::Text(t) => Some(t),
            _ => None,
        })
        .collect()
}

fn largest(album: &Album, index: usize) -> u32 {
    frames(album, index)
        .into_iter()
        .max_by(|a, b| (a.rect.w * a.rect.h).total_cmp(&(b.rect.w * b.rect.h)))
        .and_then(|f| f.photo.as_ref().map(|p| p.id))
        .unwrap()
}

fn overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
}

fn sorted(mut v: Vec<u32>) -> Vec<u32> {
    v.sort_unstable();
    v
}

#[test]
fn photos_gives_a_spread_exactly_these() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let op = format!("photos s2 p{} p{} p{}", ids[0], ids[2], ids[4]);
    let designed = run(&catalog, &album, &[&op]);
    let after = applied(&album, &designed);
    assert_eq!(
        sorted(photos_of(&after, 1)),
        sorted(vec![ids[0], ids[2], ids[4]])
    );
    assert_eq!(photos_of(&after, 2), vec![ids[3]], "p2 left spread 3");
    assert!(!photos_of(&after, 1).contains(&ids[1]), "p1 left the album");
    assert!(
        after.spreads[2].template.is_some(),
        "spread 3 laid out again"
    );
    assert_eq!(designed.label, "Put 3 photos on spread 2");
    after.check().unwrap();

    let twice = format!("photos s2 p{} p{}", ids[0], ids[0]);
    assert!(
        failed(&catalog, &album, &[&twice], false)
            .1
            .contains("listed twice")
    );
    let (_, e) = failed(&catalog, &album, &["photos s2 p999"], false);
    assert!(e.contains("not in this project"), "{e}");
}

#[test]
fn hero_puts_the_photo_in_the_largest_frame() {
    let (catalog, ids) = catalog();
    let album = blank(3);
    let add = format!("add s2 p{} p{} p{} p{}", ids[0], ids[1], ids[2], ids[4]);
    let album = applied(&album, &run(&catalog, &album, &[&add]));
    for &p in &[ids[4], ids[1]] {
        let op = format!("hero s2 p{p}");
        let after = applied(&album, &run(&catalog, &album, &[&op]));
        assert_eq!(largest(&after, 1), p);
        let mut areas: Vec<f64> = frames(&after, 1)
            .iter()
            .map(|f| f.rect.w * f.rect.h)
            .collect();
        areas.sort_by(|a, b| b.total_cmp(a));
        assert!(areas[0] >= 1.6 * areas[1], "a hero layout: {areas:?}");
        assert_eq!(photos_of(&after, 1).len(), 4);
        after.check().unwrap();
    }
    // From another spread: it joins this one and leaves the other.
    let full = filled(&catalog, &ids);
    let op = format!("hero s2 p{}", ids[2]);
    let after = applied(&full, &run(&catalog, &full, &[&op]));
    assert_eq!(largest(&after, 1), ids[2]);
    assert_eq!(photos_of(&after, 2), vec![ids[3]]);
}

#[test]
fn crop_zooms_moves_and_goes_back_to_auto() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let p = ids[0];
    let crop_of = |a: &Album| {
        frames(a, 1)
            .into_iter()
            .find(|f| f.photo.as_ref().is_some_and(|r| r.id == p))
            .unwrap()
            .crop
    };
    let before = crop_of(&album);
    let zoomed = applied(
        &album,
        &run(&catalog, &album, &[&format!("crop p{p} 1.5 0.3 0.6")]),
    );
    let c = crop_of(&zoomed);
    assert_eq!((c.zoom, c.cx, c.cy), (1.5, 0.3, 0.6));
    let kept = applied(&zoomed, &run(&catalog, &zoomed, &[&format!("crop p{p} 2")]));
    let c = crop_of(&kept);
    assert_eq!((c.zoom, c.cx, c.cy), (2.0, 0.3, 0.6), "the centre is kept");
    let auto = applied(&kept, &run(&catalog, &kept, &[&format!("crop p{p} auto")]));
    assert_eq!(crop_of(&auto), before, "auto is the smart crop again");

    // One photo across a 12 × 12 spread: 4× would print far below half of 300 DPI.
    let alone = applied(
        &album,
        &run(&catalog, &album, &[&format!("photos s2 p{p}")]),
    );
    let (_, e) = failed(&catalog, &alone, &[&format!("crop p{p} 4")], false);
    assert!(e.contains("PPI") && e.contains("zoom less"), "{e}");

    // Already soft: moving the centre or zooming out goes through, zooming further in does not.
    assert!(!look::too_soft(117.0, 117.0, 300));
    assert!(!look::too_soft(90.0, 117.0, 300));
    assert!(look::too_soft(117.0, 90.0, 300));
    assert!(!look::too_soft(250.0, 160.0, 300));
}

#[test]
fn frames_change_one_spread_or_all() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let designed = run(
        &catalog,
        &album,
        &["frames s2 border 0.5 #C9A227 radius 2 shadow soft"],
    );
    let after = applied(&album, &designed);
    for f in frames(&after, 1) {
        let border = f.border.as_ref().unwrap();
        assert_eq!((border.width_mm, border.color.as_str()), (0.5, "#C9A227"));
        assert_eq!(f.radius_mm, 2.0);
        assert!(f.shadow.is_some());
    }
    assert_eq!(
        frames(&after, 2)
            .iter()
            .map(|f| (f.border.clone(), f.radius_mm))
            .collect::<Vec<_>>(),
        frames(&album, 2)
            .iter()
            .map(|f| (f.border.clone(), f.radius_mm))
            .collect::<Vec<_>>(),
        "spread 3 is as it was"
    );
    let plain = applied(&after, &run(&catalog, &after, &["frames s* plain"]));
    for i in [1, 2] {
        for f in frames(&plain, i) {
            assert!(f.border.is_none() && f.shadow.is_none() && f.radius_mm == 0.0);
        }
    }
    let (_, e) = failed(&catalog, &album, &["frames s1 border none"], false);
    assert!(e.contains("no photo frames"), "{e}");
}

#[test]
fn frames_shape_fade_and_blend_one_photo() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let id = frames(&album, 1)[0].photo.as_ref().unwrap().id;
    let op = format!("frames p{id} shape arch fade bottom 40 blend multiply");
    let after = applied(&album, &run(&catalog, &album, &[op.as_str()]));
    let mine = |f: &&PhotoFrame| f.photo.as_ref().is_some_and(|p| p.id == id);
    let (changed, rest): (Vec<_>, Vec<_>) = frames(&after, 1).into_iter().partition(mine);
    let mask = changed[0].mask.unwrap();
    assert_eq!(mask.shape, album_doc::MaskShape::Arch);
    let fade = mask.fade.unwrap();
    assert_eq!((fade.edge, fade.size), (album_doc::FadeEdge::Bottom, 0.4));
    assert_eq!(changed[0].blend, album_doc::Blend::Multiply);
    assert!(rest.iter().all(|f| f.mask.is_none() && f.blend.is_normal()));
    let back = format!("frames p{id} shape rect fade none");
    let undone = applied(&after, &run(&catalog, &after, &[back.as_str()]));
    let f = frames(&undone, 1).into_iter().find(mine).unwrap();
    assert!(f.mask.is_none(), "a mask that cuts nothing is dropped");
    assert_eq!(f.blend, album_doc::Blend::Multiply);
    let plain = applied(&after, &run(&catalog, &after, &["frames s2 plain"]));
    let f = frames(&plain, 1).into_iter().find(mine).unwrap();
    assert!(f.mask.is_none() && f.blend.is_normal());
    let op = format!("frames p{id} brush 30");
    let brushed = applied(&album, &run(&catalog, &album, &[op.as_str()]));
    let f = frames(&brushed, 1).into_iter().find(mine).unwrap();
    assert_eq!(f.mask.unwrap().brush, Some(album_doc::Brush { size: 0.3 }));
    assert_eq!(f.mask.unwrap().shape, album_doc::MaskShape::Rect);
    let off = format!("frames p{id} brush none");
    let gone = applied(&brushed, &run(&catalog, &brushed, &[off.as_str()]));
    let f = frames(&gone, 1).into_iter().find(mine).unwrap();
    assert!(f.mask.is_none(), "a brush taken off leaves no mask");
}

#[test]
fn text_add_finds_free_space_and_keeps_clear_of_photos() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let tokens = tokens_for(&album.style, &album.preset);
    for side in ["top", "bottom", "left", "right", "middle"] {
        let op = format!("text s2 add \"Est. 2026\" at={side}");
        let Ok(designed) = design_edits(
            &catalog,
            &album,
            &[],
            &album_doc::Looks::builtin(),
            &no_colors(),
            &[parse_op(&op).unwrap()],
            false,
        ) else {
            continue; // no room on that side of this layout
        };
        let after = applied(&album, &designed);
        let added = texts(&after, 1)[0];
        assert_eq!(added.text, "Est. 2026");
        assert_eq!(
            (added.font.as_str(), added.size_pt),
            (tokens.body_font.as_str(), 14.0)
        );
        for f in frames(&after, 1) {
            assert!(!overlap(&added.rect, &f.rect), "{side}: over a photo");
        }
        let safe = album.preset.safe_mm;
        let s = album.preset.spread();
        assert!(added.rect.x >= safe && added.rect.y >= safe);
        assert!(
            added.rect.x + added.rect.w <= s.w - safe && added.rect.y + added.rect.h <= s.h - safe
        );
    }
    let (_, e) = failed(
        &catalog,
        &album,
        &["text s2 add \"Huge\" at=top size=200"],
        false,
    );
    assert!(
        e.contains("No room") && e.contains("at=top") && e.contains("on=photos"),
        "{e}"
    );
    // Over the photos: inside the largest photo, white with a shadow, in the safe area.
    let over = run(
        &catalog,
        &album,
        &["text s2 add \"Forever\" at=bottom on=photos size=30"],
    );
    let after = applied(&album, &over);
    let t = texts(&after, 1)[0];
    let big = frames(&after, 1)
        .into_iter()
        .max_by(|a, b| (a.rect.w * a.rect.h).total_cmp(&(b.rect.w * b.rect.h)))
        .unwrap();
    assert!(t.rect.x >= big.rect.x && t.rect.x + t.rect.w <= big.rect.x + big.rect.w);
    assert!(t.rect.y >= big.rect.y && t.rect.y + t.rect.h <= big.rect.y + big.rect.h);
    assert!(
        t.rect.y + t.rect.h > big.rect.y + big.rect.h / 2.0,
        "in the photo's lower half"
    );
    assert_eq!(t.color, "#FFFFFF");
    assert!(t.shadow.is_some());
    // On black, the style's dark text would not read.
    let night = run(
        &catalog,
        &album,
        &["background s2 #000000", "text s2 add \"Night\" at=middle"],
    );
    let after = applied(&album, &night);
    assert_eq!(texts(&after, 1)[0].color, "#FFFFFF");
}

#[test]
fn text_looks_boxes_and_removal() {
    let (catalog, _) = catalog();
    let album = blank(2);
    let titled = applied(&album, &run(&catalog, &album, &["text s1 \"Our day\""]));
    let before = texts(&titled, 0)[0].clone();
    let styled = applied(
        &titled,
        &run(
            &catalog,
            &titled,
            &["text s1 font=\"Great Vibes\" size=60 color=#C9A227"],
        ),
    );
    let t = texts(&styled, 0)[0];
    assert_eq!(
        (t.text.as_str(), t.font.as_str(), t.color.as_str()),
        ("Our day", "Great Vibes", "#C9A227")
    );
    assert_eq!(t.size_pt, 60.0);
    let ratio = t.rect.h / before.rect.h;
    assert!(
        (ratio - 60.0 / before.size_pt).abs() < 1e-9,
        "the box grows with the size"
    );

    let (_, e) = failed(&catalog, &titled, &["text s1 2 \"More\""], false);
    assert!(e.contains("has 1 text box, not 2"), "{e}");
    let (_, e) = failed(&catalog, &titled, &["text s1 font=Comic"], false);
    assert!(
        e.contains("No font") && e.contains("Playfair Display"),
        "{e}"
    );

    let two = applied(
        &titled,
        &run(&catalog, &titled, &["text s1 add \"Est. 2026\" at=bottom"]),
    );
    assert_eq!(texts(&two, 0).len(), 2);
    let one = applied(&two, &run(&catalog, &two, &["text s1 2 \"\""]));
    assert_eq!(texts(&one, 0).len(), 1);
    assert_eq!(texts(&one, 0)[0].text, "Our day");
}

#[test]
fn a_creative_batch_is_all_or_nothing_and_one_undo_step() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let photos = format!("photos s2 p{} p{} p{}", ids[0], ids[1], ids[4]);
    let hero = format!("hero s2 p{}", ids[4]);
    let crop = format!("crop p{} 1.3", ids[0]);
    let lines = [
        photos.as_str(),
        hero.as_str(),
        "background s2 #000000",
        "frames s2 border 0.6 #C9A227 shadow soft",
        "text s2 add \"Forever\" at=bottom on=photos font=\"Great Vibes\" size=30 color=#C9A227",
        crop.as_str(),
    ];
    let mut bad = lines.to_vec();
    bad.push("crop p999 2");
    let (index, e) = failed(&catalog, &album, &bad, false);
    assert_eq!(index, 6, "{e}");

    let designed = run(&catalog, &album, &lines);
    assert_eq!(designed.label, "Made 6 changes");
    let mut session = AlbumSession::new(album.clone(), History::default());
    session
        .edit(&designed.edits, Some(designed.label.clone()), 1.0)
        .unwrap();
    assert_eq!(largest(session.album(), 1), ids[4]);
    session.album().check().unwrap();
    session.undo(2.0).unwrap();
    // Ids and the revision only go forward; everything shown is as it was.
    assert_eq!(
        session.album().spreads,
        album.spreads,
        "one undo gives the album back"
    );
}

#[test]
fn adjust_changes_a_photo_or_a_spreads_photos() {
    let (catalog, ids) = catalog();
    let album = filled(&catalog, &ids);
    let after = applied(&album, &run(&catalog, &album, &["adjust s2 warmth=30 bw"]));
    for f in frames(&after, 1) {
        let a = f.adjust.as_ref().unwrap();
        assert!(a.mono && a.warmth == 30.0, "{a:?}");
    }
    assert!(
        frames(&after, 2).iter().all(|f| f.adjust.is_none()),
        "spread 3 is as it was"
    );
    let one = frames(&after, 1)[0].photo.as_ref().unwrap().id;
    let cleared = applied(
        &after,
        &run(&catalog, &after, &[&format!("adjust p{one} none")]),
    );
    let mut adjusted = frames(&cleared, 1).into_iter().map(|f| f.adjust.is_some());
    assert_eq!(adjusted.next(), Some(false), "p{one} is back as it was");
    assert!(adjusted.all(|a| a), "the others keep theirs");
    let looked = applied(
        &after,
        &run(&catalog, &after, &["adjust s2 look=sepia amount=40"]),
    );
    for f in frames(&looked, 1) {
        let a = f.adjust.as_ref().unwrap();
        assert!(a.mono && a.look.as_deref() == Some("sepia") && a.look_amount == 40.0);
    }
    let (_, e) = failed(&catalog, &album, &["adjust s1 exposure=1"], false);
    assert!(e.contains("no photos to adjust"), "{e}");
    let (_, e) = failed(&catalog, &after, &["adjust s2 look=teal"], false);
    assert!(
        e.contains("No look \"teal\". The looks: warm-film,") && e.ends_with("sepia, or none."),
        "{e}"
    );
}
