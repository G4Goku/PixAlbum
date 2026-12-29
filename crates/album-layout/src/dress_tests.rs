use album_doc::{Fade, FadeEdge, Shadow, Spread, builtin_presets};

use super::*;
use crate::color::luminance;
use crate::{Library, PhotoInfo, arrange, group, score, styles_with_tokens, tokens, tokens_for};

/// A pale back photo over a coloured page, a black and white one with a white edge, a block
/// between them, and a word on each.
const DESIGN: &str = r##"[{"id":"z1","scope":"spread","fold":true,"page":"soft","free":[
  {"x":-0.05,"y":-0.05,"w":1.1,"h":1.1,"look":{"opacity":0.3}},
  {"x":0.1,"y":0.2,"w":0.2,"h":0.5,"hero":true,"look":{"mono":true,"edge":0.01}}],
  "decor":[
  {"at":[0.5,-0.05,0.55,1.1],"over":1,"item":{"block":{"tone":"deep"}}},
  {"at":[0.6,0.4,0.3,0.1],"over":2,"item":{"words":{"sample":"Names","face":"script","size":0.08,"tone":"deep"}}},
  {"at":[0.9,0.1,0.05,0.8],"over":2,"item":{"words":{"sample":"Date","face":"title","size":0.03,"tone":"white","turn":-90}}}]}]"##;

fn preset() -> &'static Preset {
    builtin_presets()
        .iter()
        .find(|p| p.id == "square-12")
        .unwrap()
}

fn palette() -> Palette {
    Palette {
        paper: "#FFFFFF".into(),
        soft: "#EFE3D8".into(),
        accent: "#B0683C".into(),
        deep: "#3A2012".into(),
        ink: "#2B2A28".into(),
    }
}

fn flat(c: u8) -> Option<Arc<Thumb>> {
    Some(Arc::new(Thumb {
        width: 2,
        pixels: vec![[c; 3]; 4],
    }))
}

fn photo(id: u32) -> Element {
    let mut f = PhotoFrame::new(
        id,
        Rect {
            x: 10.0,
            y: 10.0,
            w: 90.0,
            h: 60.0,
        },
    );
    f.photo = Some(album_doc::PhotoRef {
        id: id * 10,
        fp: format!("fp{id}"),
    });
    Element::Photo(f)
}

fn title(id: u32, y: f64) -> Element {
    Element::Text(TextBox::new(
        id,
        Rect {
            x: 380.0,
            y,
            w: 160.0,
            h: 20.0,
        },
        "Anu & Rahul",
        "Lora",
        18.0,
    ))
}

/// `spread` laid out with the design `json`'s first layout (photos in id order), or with its
/// places only.
fn laid(spread: &Spread, json: &str, look: bool, next_id: u32) -> Spread {
    let lib = Library::from_json(json).unwrap();
    let p = preset();
    let t = tokens_for("minimal-classic", p);
    let fits = lib.fitting(p, "minimal-classic");
    let g = group(spread);
    let info = PhotoInfo {
        width: 6000,
        height: 4000,
        ..PhotoInfo::default()
    };
    let r = score(&fits[0], &vec![info; fits[0].slots.len()], p, &t, &[]).unwrap();
    let look = look.then(|| Look {
        palette: palette(),
        thumbs: vec![flat(20), flat(230)],
    });
    let with = Setting {
        preset: p,
        tokens: &t,
        look: look.as_ref(),
    };
    let a = arrange(spread, &r, &g, &with, next_id);
    Spread {
        elements: a.elements,
        background: a.background,
        design: a.design,
        ..spread.clone()
    }
}

fn start() -> Spread {
    let mut s = Spread::blank(1);
    s.elements = vec![photo(2), photo(3)];
    s
}

fn frames(s: &Spread) -> Vec<&PhotoFrame> {
    s.elements
        .iter()
        .filter_map(|e| match e {
            Element::Photo(f) => Some(f),
            _ => None,
        })
        .collect()
}

fn texts(s: &Spread) -> Vec<&TextBox> {
    s.elements
        .iter()
        .filter_map(|e| match e {
            Element::Text(t) => Some(t),
            _ => None,
        })
        .collect()
}

#[test]
fn a_design_places_its_look_in_order() {
    let s = laid(&start(), DESIGN, true, 50);
    for e in &s.elements {
        e.check().unwrap();
    }
    let kinds: Vec<&str> = s.elements.iter().map(Element::noun).collect();
    assert_eq!(
        kinds,
        [
            "photo frame",
            "shape",
            "photo frame",
            "text box",
            "text box"
        ]
    );
    assert_eq!(
        s.background,
        Background::Color {
            color: "#EFE3D8".into()
        }
    );
    let f = frames(&s);
    assert_eq!((f[0].opacity, f[0].border.is_none()), (0.3, true));
    assert!(f[1].adjust.as_ref().unwrap().mono);
    let edge = f[1].border.as_ref().unwrap();
    assert!((edge.width_mm - 3.05).abs() < 0.01 && edge.color == "#FFFFFF");
    let Element::Shape(block) = &s.elements[1] else {
        panic!()
    };
    let bleed = preset().bleed_mm;
    assert!(
        (block.rect.y + bleed).abs() < 1e-9 && (block.rect.h - 304.8 - 2.0 * bleed).abs() < 1e-6,
        "a block past the edge fills the bleed: {:?}",
        block.rect
    );
    let mark = s.design.as_ref().unwrap();
    assert_eq!(
        (mark.placed.len(), mark.mono.len(), mark.edged.len()),
        (3, 1, 1)
    );
}

#[test]
fn words_read_on_what_is_under_them() {
    let s = laid(&start(), DESIGN, true, 50);
    let t = texts(&s);
    assert!(t.iter().all(|t| t.sample));
    assert_eq!(
        t[0].color, "#FFFFFF",
        "deep words on a deep block turn white"
    );
    assert_eq!(
        (t[1].rotation, t[1].font.as_str()),
        (-90.0, "Cormorant Garamond")
    );
    let a = area(t[1]);
    assert!(
        a.w < 20.0 && a.h > 200.0 && a.x > 0.9 * 609.6 - 1.0,
        "on its side it stays in its place: {a:?}"
    );
}

#[test]
fn colours_under_words_come_from_the_photo() {
    // White words on one photo that fills the spread: white stays on a dark one, not a light one.
    let json = r##"[{"id":"z2","scope":"spread","fold":true,
      "free":[{"x":-0.05,"y":-0.05,"w":1.1,"h":1.1}],
      "decor":[{"at":[0.3,0.4,0.4,0.1],"over":1,"item":{"words":{"sample":"Names","face":"body","size":0.05,"tone":"white"}}}]}]"##;
    let lib = Library::from_json(json).unwrap();
    let p = preset();
    let t = tokens_for("minimal-classic", p);
    let mut s = Spread::blank(1);
    s.elements = vec![photo(2)];
    let g = group(&s);
    let info = PhotoInfo {
        width: 6000,
        height: 4000,
        ..PhotoInfo::default()
    };
    let fits = lib.fitting(p, "minimal-classic");
    let r = score(&fits[0], &[info], p, &t, &[]).unwrap();
    let color = |thumb| {
        let look = Look {
            palette: palette(),
            thumbs: vec![thumb],
        };
        let with = Setting {
            preset: p,
            tokens: &t,
            look: Some(&look),
        };
        let d = dress(&r, &g, &s.background, &with);
        let Element::Text(t) = &d.decor[0].1 else {
            panic!()
        };
        t.color.clone()
    };
    assert_eq!(color(flat(20)), "#FFFFFF");
    assert_eq!(color(flat(235)), "#2B2A28");
    assert_eq!(color(None), "#FFFFFF", "an unread photo keeps the design's");
}

#[test]
fn the_next_layout_takes_the_look_away() {
    let mut s = start();
    s.elements.push(title(4, 250.0));
    let own_page = s.background.clone();
    let mut a = laid(&s, DESIGN, true, 50);
    let plain = laid(&a, DESIGN, false, 90);
    assert_eq!(plain.background, own_page);
    assert_eq!(plain.design, None);
    assert_eq!(plain.elements.len(), 3, "two frames and the user's title");
    let border = &tokens_for("minimal-classic", preset()).border;
    for f in frames(&plain) {
        assert_eq!((&f.border, f.opacity), (border, 1.0), "the style's look");
        assert!(f.adjust.is_none() && f.mask.is_none());
    }

    // Words typed over a sample and a locked block are the user's now.
    for e in &mut a.elements {
        match e {
            Element::Text(t) if t.text == "Names" => {
                t.text = "Our day".into();
                t.sample = false;
            }
            Element::Shape(s) => s.locked = true,
            _ => {}
        }
    }
    let plain = laid(&a, DESIGN, false, 90);
    assert_eq!(plain.elements.len(), 5);
    let again = laid(&a, DESIGN, true, 90);
    let words: Vec<&str> = texts(&again).iter().map(|t| t.text.as_str()).collect();
    assert_eq!(
        words,
        ["Date", "Our day", "Anu & Rahul"],
        "no sample where the user's words are"
    );
}

#[test]
fn a_photo_keeps_its_own_adjustments() {
    let mut s = start();
    for e in &mut s.elements {
        if let Element::Photo(f) = e {
            f.adjust = Some(Adjust {
                exposure: 0.5,
                ..Adjust::default()
            });
        }
    }
    let a = laid(&s, DESIGN, true, 50);
    assert!(
        frames(&a)
            .iter()
            .all(|f| f.adjust.as_ref().is_some_and(|a| a.exposure == 0.5))
    );
    let b = laid(&a, DESIGN, false, 90);
    assert!(
        frames(&b).iter().all(|f| f
            .adjust
            .as_ref()
            .is_some_and(|a| a.exposure == 0.5 && !a.mono)),
        "only the design's black and white goes"
    );
}

#[test]
fn a_look_the_user_gave_a_frame_still_passes_on() {
    let mut s = start();
    let shadow = Shadow {
        dx_mm: 1.0,
        dy_mm: 1.0,
        blur_mm: 2.0,
        color: "#000000".into(),
        opacity: 0.4,
    };
    if let Element::Photo(f) = &mut s.elements[0] {
        f.shadow = Some(shadow.clone());
    }
    let b = laid(&s, DESIGN, false, 90);
    assert!(
        frames(&b)
            .iter()
            .all(|f| f.shadow.as_ref() == Some(&shadow))
    );
}

#[test]
fn a_fade_shows_less_toward_its_edge() {
    let mut f = PhotoFrame::new(
        1,
        Rect {
            x: 0.0,
            y: 0.0,
            w: 10.0,
            h: 10.0,
        },
    );
    f.mask = Some(FrameMask {
        fade: Some(Fade {
            edge: FadeEdge::Bottom,
            size: 0.4,
        }),
        ..FrameMask::default()
    });
    let fade = f.mask.and_then(|m| m.fade);
    assert_eq!(shown(fade, 0.5, 0.2), 1.0);
    assert!((shown(fade, 0.5, 0.8) - 0.5).abs() < 1e-9);
    let sides = Some(Fade {
        edge: FadeEdge::Sides,
        size: 0.5,
    });
    assert_eq!(shown(sides, 0.5, 0.0), 1.0);
    assert!((shown(sides, 0.875, 0.5) - 0.5).abs() < 1e-9);
}

#[test]
fn a_look_out_of_range_is_refused() {
    let bad = |from: &str, to: &str| Library::from_json(&DESIGN.replace(from, to)).unwrap_err();
    bad(r#""opacity":0.3"#, r#""opacity":1.3"#);
    bad(r#""over":1"#, r#""over":3"#);
    bad(r#""edge":0.01"#, r#""edge":0.5"#);
    bad(r#""turn":-90"#, r#""turn":-45"#);
    bad(r#""tone":"white""#, r##""tone":"#123456""##);
}

#[test]
fn every_style_has_a_pale_soft_and_a_dark_deep_and_words_that_read() {
    for style in styles_with_tokens() {
        let p = Palette::of_style(tokens(style));
        assert!(luminance(rgb(&p.soft)) > 0.5, "{} soft {}", style, p.soft);
        assert!(luminance(rgb(&p.deep)) < 0.2, "{} deep {}", style, p.deep);
        for wanted in [&p.ink, &p.accent, &p.soft] {
            for ground in ["#FFFFFF", p.soft.as_str(), p.deep.as_str(), "#808080"] {
                let word = readable(wanted, Some(rgb(ground)), &p.ink);
                let c = contrast(rgb(&word), rgb(ground));
                assert!(c >= READABLE, "{}: {word} on {ground} {c:.1}", style);
            }
        }
    }
}
