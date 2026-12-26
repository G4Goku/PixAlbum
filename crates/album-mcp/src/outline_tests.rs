use album_doc::{Element, NewAlbum, PhotoFrame, PhotoRef, Rect, Shape, TextBox, builtin_presets};

use super::*;

fn rect(x: f64, y: f64) -> Rect {
    Rect {
        x,
        y,
        w: 100.0,
        h: 80.0,
    }
}

fn frame(photo: Option<u32>, x: f64, y: f64) -> Element {
    let mut f = PhotoFrame::new(0, rect(x, y));
    f.photo = photo.map(|id| PhotoRef {
        id,
        fp: format!("fp{id}"),
    });
    Element::Photo(f)
}

fn text(t: &str) -> Element {
    Element::Text(TextBox::new(0, rect(400.0, 20.0), t, "Lora", 12.0))
}

/// Six spreads on square-12 (two 305 mm pages a spread): a title, a chapter of two spreads,
/// one with an empty frame and a caption, another chapter, and a blank spread.
fn album() -> Album {
    let spec = NewAlbum {
        name: "Anu & Rahul".into(),
        event: "wedding-kerala".into(),
        style: "royal-heritage".into(),
        preset: builtin_presets()
            .iter()
            .find(|p| p.id == "square-12")
            .unwrap()
            .clone(),
        spreads: 6,
    };
    let mut album = Album::new("a1b2".into(), spec, 0.0).unwrap();
    let s = &mut album.spreads;
    s[0].template = Some("title".into());
    s[0].elements = vec![text("Anu & Rahul")];
    s[1].chapter = Some("Getting ready".into());
    // Right page first in the stack, then the left page's two rows.
    s[1].elements = vec![
        frame(Some(9), 330.0, 20.0),
        frame(Some(4), 20.0, 150.0),
        frame(Some(2), 20.0, 20.0),
    ];
    s[2].chapter = Some("Getting ready".into());
    s[2].elements = vec![
        frame(Some(12), 20.0, 20.0),
        frame(None, 330.0, 20.0),
        text("A very long caption that goes on and on past thirty characters"),
    ];
    s[3].chapter = Some("Muhurtham".into());
    let corner = Rect {
        x: 200.0,
        y: 10.0,
        w: 30.0,
        h: 30.0,
    };
    s[3].elements = vec![
        frame(Some(130), 20.0, 20.0),
        Element::Shape(Shape::ornament(50, corner, "vine-corner", "#C9A24A")),
    ];
    s[4].elements = vec![frame(Some(4), 20.0, 20.0)];
    album
}

#[test]
fn outlines_every_spread_in_a_few_words() {
    insta::assert_snapshot!(outline(&album(), &[]), @r#"
    album a1b2 Anu & Rahul · square-12 · royal-heritage · 6 spreads · 5 photos
    s1 title "Anu & Rahul"
    s2 Getting ready: p0002 p0004 p0009
    s3 p0012 [1 empty] "A very long caption that goes…"
    s4 Muhurtham: p0130 [1 ornament]
    s5 p0004
    s6 blank
    "#);
}

#[test]
fn lists_the_spreads_asked_for_and_caps_long_albums() {
    let album = album();
    insta::assert_snapshot!(outline(&album, &[2, 4]), @"
    album a1b2 Anu & Rahul · square-12 · royal-heritage · 6 spreads · 5 photos
    s2 Getting ready: p0002 p0004 p0009
    s4 Muhurtham: p0130 [1 ornament]
    ");
    // A chapter is named on a later spread when the outline starts there.
    assert_eq!(
        line(&album, 3),
        "s3 p0012 [1 empty] \"A very long caption that goes…\""
    );

    let mut long = album.clone();
    long.spreads = (0..70).map(|_| album.spreads[4].clone()).collect();
    let text = outline(&long, &[]);
    assert_eq!(text.lines().count(), 1 + MAX_SPREADS + 1);
    assert!(text.ends_with("\n10 more: view spreads=61-70"), "{text}");
    // About 4 characters a token: an outline line stays near 10 tokens a photo-light spread.
    assert!(text.len() / 4 <= 60 * 10, "{} tokens", text.len() / 4);
}
