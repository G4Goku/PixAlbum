use album_doc::{Adjust, Background, PhotoRef, Rect, Spread, album_from_json};
use album_render::Image;
use skia_safe::{Color, surfaces};

use super::*;

/// Near neutral, as colour photos are: not black and white.
const GREY: (u8, u8, u8) = (132, 128, 122);
const WARM: (u8, u8, u8) = (170, 128, 80);
const COOL: (u8, u8, u8) = (100, 128, 170);
const DARK: (u8, u8, u8) = (30, 30, 30);

/// Photo id → a solid colour.
struct Solid(HashMap<u32, (u8, u8, u8)>);

impl Images for Solid {
    fn image(&self, photo: u32) -> Option<Image> {
        let (r, g, b) = *self.0.get(&photo)?;
        let mut surface = surfaces::raster_n32_premul((32, 24)).unwrap();
        surface.canvas().clear(Color::from_rgb(r, g, b));
        Some(surface.image_snapshot())
    }
}

/// One spread whose frame `i` (id `i + 1`) shows photo `i + 1` in `colours[i]`, each 30 × 20 mm.
fn scene(colours: &[(u8, u8, u8)]) -> (Album, Solid) {
    let mut album = album_from_json(include_bytes!("../../../fixtures/render/album.json")).unwrap();
    let elements = (0..colours.len() as u32)
        .map(|i| {
            let mut f = PhotoFrame::new(
                i + 1,
                Rect {
                    x: 5.0 + 32.0 * f64::from(i),
                    y: 5.0,
                    w: 30.0,
                    h: 20.0,
                },
            );
            f.photo = Some(PhotoRef {
                id: i + 1,
                fp: String::new(),
            });
            Element::Photo(f)
        })
        .collect();
    album.spreads = vec![Spread {
        id: 1,
        background: Background::Color {
            color: "#ffffff".into(),
        },
        elements,
        template: None,
        chapter: None,
        design: None,
    }];
    let photos = colours
        .iter()
        .enumerate()
        .map(|(i, c)| (i as u32 + 1, *c))
        .collect();
    (album, Solid(photos))
}

fn frame_mut(album: &mut Album, id: u32) -> &mut PhotoFrame {
    match album.spreads[0].elements.iter_mut().find(|e| e.id() == id) {
        Some(Element::Photo(f)) => f,
        _ => panic!("no frame {id}"),
    }
}

/// (element, shift) of each issue.
fn check(album: &Album, images: &Solid) -> Vec<(u32, ToneShift)> {
    let tones = frame_tones(album, &[], images);
    consistency(album, &tones)
        .into_iter()
        .map(|i| match i.problem {
            Problem::Tone { shift, .. } => (i.element.unwrap(), shift),
            p => panic!("not a tone problem: {p:?}"),
        })
        .collect()
}

#[test]
fn lab_matches_reference_values() {
    let lin = linear_table();
    let close = |(l, a, b): (f64, f64, f64), want: (f64, f64, f64)| {
        assert!(
            (l - want.0).abs() < 0.5 && (a - want.1).abs() < 0.5 && (b - want.2).abs() < 0.5,
            "{l} {a} {b} vs {want:?}"
        );
    };
    close(lab_of(1.0, 1.0, 1.0), (100.0, 0.0, 0.0));
    close(lab_of(lin[128], lin[128], lin[128]), (53.59, 0.0, 0.0));
    close(lab_of(1.0, 0.0, 0.0), (54.29, 80.81, 69.89));
}

#[test]
fn a_photo_much_warmer_than_the_rest_is_named() {
    let (album, images) = scene(&[GREY, GREY, WARM, GREY]);
    assert_eq!(check(&album, &images), [(3, ToneShift::Warmer)]);
    let (album, images) = scene(&[GREY, COOL, GREY]);
    assert_eq!(check(&album, &images), [(2, ToneShift::Cooler)]);
    let (album, images) = scene(&[GREY, GREY, GREY]);
    assert!(check(&album, &images).is_empty());
}

#[test]
fn a_photo_much_darker_is_named_once() {
    let (album, images) = scene(&[WARM, DARK, WARM]);
    assert_eq!(check(&album, &images), [(2, ToneShift::Darker)]);
}

#[test]
fn black_and_white_has_no_warmth_to_compare() {
    let (mut album, images) = scene(&[WARM, WARM, WARM]);
    frame_mut(&mut album, 2).adjust = Some(Adjust {
        mono: true,
        ..Adjust::default()
    });
    assert!(check(&album, &images).is_empty());
}

#[test]
fn of_two_photos_the_smaller_is_named() {
    let (mut album, images) = scene(&[GREY, WARM]);
    assert_eq!(check(&album, &images), [(2, ToneShift::Warmer)]);
    frame_mut(&mut album, 1).rect.w = 10.0;
    assert_eq!(check(&album, &images), [(1, ToneShift::Cooler)]);
}

#[test]
fn adjustments_and_looks_count() {
    // A cast the warmth slider can take back (the strong one above is past its reach).
    let (mut album, images) = scene(&[GREY, (112, 128, 152), GREY]);
    assert_eq!(check(&album, &images), [(2, ToneShift::Cooler)]);
    frame_mut(&mut album, 2).adjust = Some(Adjust {
        warmth: 100.0,
        ..Adjust::default()
    });
    assert!(
        check(&album, &images).is_empty(),
        "warmed back toward the others: {:?}",
        frame_tones(&album, &[], &images)
    );
    let (mut album, images) = scene(&[WARM, WARM, WARM]);
    frame_mut(&mut album, 3).adjust = Some(Adjust {
        exposure: -2.5,
        ..Adjust::default()
    });
    assert_eq!(check(&album, &images), [(3, ToneShift::Darker)]);
    let (mut album, images) = scene(&[GREY, GREY, GREY]);
    frame_mut(&mut album, 1).adjust = Some(Adjust {
        look: Some("golden-hour".into()),
        ..Adjust::default()
    });
    assert!(check(&album, &images).is_empty(), "a mild look is a choice");
    frame_mut(&mut album, 1).adjust.as_mut().unwrap().look = Some("sepia".into());
    assert_eq!(check(&album, &images), [(1, ToneShift::Warmer)]);
}

#[test]
fn hidden_and_empty_frames_are_left_out() {
    let (mut album, images) = scene(&[GREY, GREY, WARM]);
    frame_mut(&mut album, 3).hidden = true;
    assert!(check(&album, &images).is_empty());
    let (mut album, images) = scene(&[GREY, WARM]);
    frame_mut(&mut album, 1).photo = None;
    assert!(
        check(&album, &images).is_empty(),
        "one photo left: nothing to compare"
    );
}

#[test]
fn only_the_spreads_asked_for_are_measured() {
    let (album, images) = scene(&[GREY, WARM, GREY]);
    assert!(frame_tones(&album, &[9], &images).is_empty());
    assert_eq!(frame_tones(&album, &[1], &images).len(), 3);
}
