use album_doc::{Foil, ornaments};
use skia_safe::{AlphaType, Color, ColorType, ImageInfo, Paint, Rect, surfaces};

use super::*;
use crate::foil::foil_shader;

fn get(id: &str) -> &'static Ornament {
    ornaments().get(id).unwrap()
}

#[test]
fn every_ornament_reads_whole_and_stays_in_its_view() {
    for o in &ornaments().ornaments {
        let cmds = parse(&o.d);
        let letters = o.d.chars().filter(|c| c.is_ascii_alphabetic()).count();
        assert_eq!(cmds.len(), letters, "{} reads to its end", o.id);
        let [vw, vh] = o.view;
        // In its own view box (one tile for a strip), the art stays inside it.
        let path = ornament_path_in(o, vw as f32, vh as f32);
        let b = path.bounds();
        let (sx, sy) = (vw as f32 * 0.01, vh as f32 * 0.01);
        assert!(
            b.left >= -sx
                && b.top >= -sy
                && b.right <= vw as f32 + sx
                && b.bottom <= vh as f32 + sy,
            "{} bounds {b:?}",
            o.id
        );
        assert!(b.width() > vw as f32 * 0.5, "{} fills its view", o.id);
    }
}

/// The path in its view, as `ornament_path` places it there.
fn ornament_path_in(o: &Ornament, w: f32, h: f32) -> Path {
    ornament_path(o, w, h)
}

#[test]
fn art_keeps_its_proportions_centred() {
    // A 200 × 30 divider in a 100 × 100 box: 100 wide, 15 high, in the middle.
    let b = *ornament_path(get("scroll-divider"), 100.0, 100.0).bounds();
    assert!(b.width() <= 100.5 && b.width() > 90.0, "{b:?}");
    assert!(b.height() <= 15.5, "{b:?}");
    assert!((b.center_y() - 50.0).abs() < 2.0, "{b:?}");
}

#[test]
fn a_strip_runs_the_whole_length() {
    let o = get("sprocket-edge");
    for w in [7.0, 100.0, 333.0] {
        let b = *ornament_path(o, w, 6.0).bounds();
        assert!(
            b.left.abs() < 0.01 && (b.right - w).abs() < 0.01,
            "{w}: {b:?}"
        );
        assert_eq!(
            placements(o, f64::from(w), 6.0).len() as u32,
            strip_tiles(o.view, f64::from(w), 6.0)
        );
    }
}

#[test]
fn parse_stops_at_what_it_does_not_read() {
    assert_eq!(
        parse("M1 2L3 4C1 2 3 4 5 6Z"),
        vec![
            Cmd::Move(1.0, 2.0),
            Cmd::Line(3.0, 4.0),
            Cmd::Cubic([1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
            Cmd::Close
        ]
    );
    assert_eq!(parse("M1 2Q3 4 5 6"), vec![Cmd::Move(1.0, 2.0)]);
    assert_eq!(parse("M1"), vec![]);
}

/// RGBA of a `w × h` mm square painted with `foil` (or flat mid gold), at 6 px per mm.
fn painted(foil: Option<Foil>, seed: u32) -> Vec<[u8; 4]> {
    let (w, h, px) = (30.0, 20.0, 6.0);
    let (pw, ph) = ((w * px) as i32, (h * px) as i32);
    let mut surface = surfaces::raster_n32_premul((pw, ph)).unwrap();
    let canvas = surface.canvas();
    canvas.clear(Color::WHITE);
    canvas.scale((px, px));
    let mut paint = Paint::new(crate::color::color4f("#C9A24A", 1.0), None);
    if let Some(f) = foil {
        paint.set_shader(foil_shader(f, w, h, seed).expect("the foil compiles"));
    }
    canvas.draw_rect(Rect::from_wh(w, h), &paint);
    let info = ImageInfo::new((pw, ph), ColorType::RGBA8888, AlphaType::Unpremul, None);
    let mut out = vec![0u8; (pw * ph * 4) as usize];
    assert!(surface.read_pixels(&info, &mut out, pw as usize * 4, (0, 0)));
    out.as_chunks::<4>().0.to_vec()
}

#[test]
fn foil_has_a_sheen_within_its_colours() {
    let flat = painted(None, 1);
    for foil in Foil::ALL {
        let px = painted(Some(foil), 1);
        assert_ne!(px, flat);
        let [dark, _, light] = ornaments()
            .foil(foil)
            .each_ref()
            .map(|c| crate::color::color4f(c, 1.0));
        let lum =
            |p: &[u8; 4]| (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) as f32 / 765.0;
        let (lo, hi) = (
            (dark.r + dark.g + dark.b) / 3.0 * 0.9,
            // The grain lifts the light colour by up to about 6%.
            (light.r + light.g + light.b) / 3.0 * 1.07,
        );
        let (min, max) = px
            .iter()
            .fold((1.0f32, 0.0f32), |(a, b), p| (a.min(lum(p)), b.max(lum(p))));
        assert!(
            min >= lo && max <= hi,
            "{foil:?}: {min}..{max} not in {lo}..{hi}"
        );
        // A sheen: bright and dark parts both.
        assert!(max - min > 0.25, "{foil:?}: {min}..{max}");
    }
}

#[test]
fn the_seed_moves_the_sheen() {
    assert_ne!(painted(Some(Foil::Gold), 1), painted(Some(Foil::Gold), 2));
    assert_eq!(painted(Some(Foil::Gold), 7), painted(Some(Foil::Gold), 7));
}
