use album_doc::{
    Album, Element, NewAlbum, PhotoFrame, PhotoRef, Rect, TextAlign, TextBox, builtin_presets,
};

use super::*;

fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

fn album(elements: Vec<Element>) -> Album {
    let preset = builtin_presets()
        .iter()
        .find(|p| p.id == "sheet-12x36")
        .unwrap()
        .clone();
    let spec = NewAlbum {
        name: "Tags".into(),
        event: "wedding".into(),
        style: "royal-heritage".into(),
        preset,
        spreads: 1,
    };
    let mut album = Album::new("a1".into(), spec, 0.0).unwrap();
    album.spreads[0].elements = elements;
    album
}

fn photo(id: u32, photo: Option<u32>, r: Rect) -> Element {
    let mut f = PhotoFrame::new(id, r);
    f.photo = photo.map(|id| PhotoRef {
        id,
        fp: String::new(),
    });
    Element::Photo(f)
}

fn text(id: u32, locked: bool, hidden: bool) -> Element {
    let mut t = TextBox::new(
        id,
        rect(10.0, 10.0 * f64::from(id), 80.0, 8.0),
        "x",
        "Lora",
        12.0,
    );
    t.locked = locked;
    t.hidden = hidden;
    Element::Text(t)
}

fn tags_of(album: &Album) -> Vec<SheetTag> {
    let photo = |id: u32| format!("p{id:04}");
    // Photo 1 is 3000 px wide, photo 2 is 12000 px wide.
    let size = |id: u32| match id {
        1 => Some((3000, 2000)),
        2 => Some((12000, 8000)),
        _ => None,
    };
    spread_tags(
        album,
        0,
        &Tags {
            photo: &photo,
            size: &size,
        },
    )
}

#[test]
fn photos_carry_their_ids_and_soft_ones_their_ppi() {
    let a = album(vec![
        photo(1, Some(1), rect(7.0, 7.0, 600.0, 290.0)),
        photo(2, Some(2), rect(620.0, 7.0, 280.0, 140.0)),
        photo(3, Some(3), rect(620.0, 160.0, 140.0, 140.0)),
        photo(4, None, rect(770.0, 160.0, 130.0, 140.0)),
    ]);
    let tags = tags_of(&a);
    let texts: Vec<&str> = tags.iter().map(|t| t.text.as_str()).collect();
    // 3000 px across 600 mm prints at 127 PPI, below 2/3 of 300; 12000 across 280 mm at 1089.
    assert_eq!(texts, ["p0001 127ppi", "p0002", "p0003", "empty"]);
    assert_eq!(
        tags.iter().map(|t| t.warn).collect::<Vec<_>>(),
        [true, false, false, false]
    );
    assert_eq!(tags[1].at_mm, (620.0, 7.0));
}

#[test]
fn text_boxes_are_numbered_as_the_text_op_counts_them() {
    let a = album(vec![
        text(1, false, false),
        text(2, true, false),
        text(3, false, true),
        text(4, false, false),
    ]);
    let texts: Vec<String> = tags_of(&a).into_iter().map(|t| t.text).collect();
    // The locked box is not counted; the hidden one is counted but not tagged.
    assert_eq!(texts, ["t1", "t3"]);
}

#[test]
fn a_text_tag_sits_before_the_first_line() {
    let mut t = TextBox::new(1, rect(100.0, 50.0, 400.0, 20.0), "Our day", "Lora", 36.0);
    let a = |t: &TextBox| album(vec![Element::Text(t.clone())]);
    let at = |t: &TextBox| tags_of(&a(t))[0].clone();
    assert!(at(&t).before);
    assert_eq!(at(&t).at_mm, (100.0, 50.0), "left-aligned: the box's edge");
    // 7 characters of 36 pt: about 44 mm wide.
    t.align = TextAlign::Center;
    let (x, _) = at(&t).at_mm;
    assert!((x - 278.0).abs() < 1.0, "{x}");
    t.align = TextAlign::Right;
    let (x, _) = at(&t).at_mm;
    assert!((x - 455.5).abs() < 1.0, "{x}");
}

#[test]
fn only_what_preflight_warns_about_is_red() {
    // 3000 px across 381 mm (15 in) prints at 200 PPI: 2/3 of 300, not below it.
    let a = album(vec![photo(1, Some(1), rect(7.0, 7.0, 381.0, 254.0))]);
    assert_eq!(tags_of(&a)[0].text, "p0001");
    let a = album(vec![photo(1, Some(1), rect(7.0, 7.0, 390.0, 254.0))]);
    assert_eq!(tags_of(&a)[0].text, "p0001 195ppi");
}

#[test]
fn a_turned_frame_tags_its_bounding_box() {
    assert_eq!(corner(10.0, 20.0, 40.0, 20.0, 0.0), (10.0, 20.0));
    let (x, y) = corner(10.0, 20.0, 40.0, 20.0, 90.0);
    assert!(
        (x - 20.0).abs() < 1e-9 && (y - 10.0).abs() < 1e-9,
        "{x} {y}"
    );
}
