//! Parity goldens. skia-safe renders each spread of the parity album (`scenes.rs`) and the
//! result must match the committed PNG in `fixtures/render/`; `packages/renderer` checks
//! CanvasKit against the same files. After a deliberate change to the scenes or the renderer,
//! run once with `UPDATE_GOLDENS=1` and look at the new images before committing them.

#[path = "support/scenes.rs"]
mod scenes;

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use album_doc::testkit::renamed_font;
use album_doc::{
    Crop, CustomFonts, Element, Rect as MmRect, TextBox, album_from_json, album_to_json,
};
use album_render::{
    Fonts, Images, MM_PER_PT, encode_png, font_opens, photo_placement, render_spread, rgba_pixels,
    ssim::ssim,
};
use scenes::scenes_fonts::OWN_FAMILY;
use serde_json::json;
use skia_safe::{
    Color, Color4f, Data, Image, Paint, Point, Rect, TileMode,
    gradient::{Colors, Gradient, Interpolation, shaders::linear_gradient},
    surfaces,
};

/// Pixels per millimetre of the goldens (498 × 198 px spreads).
const PX_PER_MM: f32 = 3.0;
/// skia-safe against its own goldens: only float differences between machines.
const MIN_SSIM: f64 = 0.995;

/// Style key of the scene's own family → bundled file it is made from.
const OWN_FILES: [(&str, &str); 2] = [
    ("400", "playfairdisplay/PlayfairDisplay-Regular.ttf"),
    ("700", "playfairdisplay/PlayfairDisplay-Bold.ttf"),
];

fn dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/render")
}

fn updating() -> bool {
    std::env::var_os("UPDATE_GOLDENS").is_some()
}

fn golden_name(index: usize) -> String {
    format!("spread-{:02}-{}.png", index + 1, scenes::NAMES[index])
}

/// A test photo with large, asymmetric features, so a wrong crop or flip shows.
fn make_photo(w: i32, h: i32, sky: [&str; 2], sun: (f32, f32, f32)) -> Vec<u8> {
    let mut surface = surfaces::raster_n32_premul((w, h)).unwrap();
    let canvas = surface.canvas();
    let hex = |c: &str| {
        let v = u32::from_str_radix(&c[1..], 16).unwrap();
        Color4f::from(Color::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
    };
    let colors = [hex(sky[0]), hex(sky[1])];
    let gradient = Gradient::new(
        Colors::new_evenly_spaced(&colors, TileMode::Clamp, None),
        Interpolation::default(),
    );
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_shader(linear_gradient(
        (Point::new(0.0, 0.0), Point::new(0.0, h as f32)),
        &gradient,
        None,
    ));
    canvas.draw_rect(Rect::from_wh(w as f32, h as f32), &paint);
    let solid = |c: &str| {
        let mut p = Paint::new(hex(c), None);
        p.set_anti_alias(true);
        p
    };
    canvas.draw_circle((sun.0, sun.1), sun.2, &solid("#FFD25A"));
    let ground = h as f32 * 0.72;
    canvas.draw_rect(
        Rect::from_ltrb(0.0, ground, w as f32, h as f32),
        &solid("#2E6B3A"),
    );
    canvas.draw_rect(
        Rect::from_xywh(w as f32 * 0.08, ground - 60.0, 50.0, 60.0),
        &solid("#9C2F2F"),
    );
    let mut stripe = solid("#151417");
    stripe.set_stroke_width(6.0);
    for k in 0..6 {
        let x = k as f32 * 22.0;
        canvas.draw_line((x, 0.0), (x + 60.0, 60.0), &stripe);
    }
    encode_png(&surface.image_snapshot()).unwrap()
}

/// Crop placements both renderers must agree on: inputs plus the expected rectangle.
fn crop_cases() -> serde_json::Value {
    let inputs = [
        (600.0, 400.0, 100.0, 100.0, 0.5, 0.5, 1.0),
        (600.0, 400.0, 100.0, 100.0, 0.0, 0.5, 1.0),
        (600.0, 400.0, 100.0, 100.0, 1.0, 0.5, 1.0),
        (600.0, 400.0, 100.0, 100.0, 0.25, 0.75, 2.0),
        (600.0, 400.0, 100.0, 100.0, 0.0, 1.0, 0.6),
        (400.0, 600.0, 160.0, 60.0, 0.5, 0.3, 1.0),
        (400.0, 600.0, 160.0, 60.0, 0.5, 0.3, 0.25),
        (3000.0, 2000.0, 30.0, 48.0, 0.9, 0.1, 3.5),
        (2048.0, 1365.0, 166.0, 66.0, 0.5, 0.4, 1.3),
        (0.0, 400.0, 100.0, 50.0, 0.5, 0.5, 1.0),
    ];
    let cases: Vec<_> = inputs
        .iter()
        .map(|&(iw, ih, fw, fh, cx, cy, zoom)| {
            let p = photo_placement(iw, ih, fw, fh, Crop { cx, cy, zoom });
            json!({
                "image": [iw, ih], "frame": [fw, fh], "crop": { "cx": cx, "cy": cy, "zoom": zoom },
                "expect": [p.x, p.y, p.w, p.h],
            })
        })
        .collect();
    json!(cases)
}

/// Every text box of the parity album as native Skia lays it out; CanvasKit must agree.
fn text_cases(fonts: &Fonts) -> serde_json::Value {
    let album = scenes::album();
    let mut cases = Vec::new();
    for (index, spread) in album.spreads.iter().enumerate() {
        for e in &spread.elements {
            if let Element::Text(t) = e {
                let m = fonts.measure(t).unwrap();
                cases.push(json!({
                    "spread": index, "id": t.id,
                    "heightMm": m.height_mm, "widthMm": m.width_mm, "lines": m.lines,
                }));
            }
        }
    }
    json!(cases)
}

struct Photos(HashMap<u32, Image>);

impl Images for Photos {
    fn image(&self, photo: u32) -> Option<Image> {
        self.0.get(&photo).cloned()
    }
}

fn photos() -> Photos {
    let mut map = HashMap::new();
    for id in [1u32, 2] {
        let bytes = std::fs::read(dir().join(format!("photo-{id}.png"))).unwrap();
        map.insert(id, Image::from_encoded(Data::new_copy(&bytes)).unwrap());
    }
    Photos(map)
}

/// The bundled fonts and the own-fonts scene's: bundled files under another name, in a folder.
fn fonts() -> Fonts {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    let dir = tempfile::tempdir().unwrap();
    for (key, file) in OWN_FILES {
        let bytes = std::fs::read(assets.join(file)).unwrap();
        let (style, bits) = match key {
            "700" => ("Bold", (true, false)),
            _ => ("Regular", (false, false)),
        };
        let own = renamed_font(&bytes, OWN_FAMILY, style, bits);
        assert!(font_opens(&own));
        std::fs::write(dir.path().join(format!("nila-{key}.ttf")), own).unwrap();
    }
    Fonts::load_with(&assets, &CustomFonts::load(None, dir.path())).unwrap()
}

#[test]
fn an_own_font_draws_like_the_file_it_is() {
    let fonts = fonts();
    let mut t = TextBox::new(
        1,
        MmRect {
            x: 0.0,
            y: 0.0,
            w: 200.0,
            h: 10.0,
        },
        "Our day",
        "Playfair Display",
        18.0,
    );
    for weight in [400, 700] {
        t.weight = weight;
        t.font = "Playfair Display".into();
        let bundled = fonts.measure(&t).unwrap();
        t.font = OWN_FAMILY.into();
        assert_eq!(fonts.measure(&t).unwrap(), bundled, "{weight}");
    }
    t.font = "Gone Test".into();
    let missing = fonts.measure(&t).unwrap();
    t.font = "Poppins".into();
    assert_eq!(missing, fonts.measure(&t).unwrap());
}

#[test]
fn files_that_are_not_fonts_do_not_open() {
    assert!(!font_opens(b"") && !font_opens(b"\0\x01\0\0 not a font at all"));
    let dir = tempfile::tempdir().unwrap();
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    let lora = std::fs::read(assets.join("lora/Lora-Regular.ttf")).unwrap();
    let own = renamed_font(&lora, "Half", "Regular", (false, false));
    std::fs::write(dir.path().join("half.ttf"), &own).unwrap();
    let custom = CustomFonts::load(None, dir.path());
    assert!(custom.has("Half"));
    // Damaged after it was listed: the rest still loads.
    std::fs::write(dir.path().join("half.ttf"), b"gone").unwrap();
    assert!(Fonts::load_with(&assets, &custom).is_ok());
}

#[test]
fn text_height_is_lines_times_size_times_spacing() {
    let fonts = fonts();
    let mut t = TextBox::new(
        1,
        MmRect {
            x: 0.0,
            y: 0.0,
            w: 60.0,
            h: 10.0,
        },
        "One line",
        "Lora",
        18.0,
    );
    let line = 18.0 * MM_PER_PT * 1.2;
    assert!(
        (fonts.height_mm(&t) - line).abs() < 0.05,
        "{}",
        fonts.height_mm(&t)
    );
    t.text = "One\nTwo\nThree".into();
    t.line_height = 2.0;
    let three = 3.0 * 18.0 * MM_PER_PT * 2.0;
    assert!(
        (fonts.height_mm(&t) - three).abs() < 0.05,
        "{}",
        fonts.height_mm(&t)
    );
    t.text.clear();
    assert_eq!(fonts.height_mm(&t), 0.0);
    assert_eq!(Fonts::none().height_mm(&t), 0.0);
}

/// Writes the photos, album, crop cases and manifest once per run when updating.
fn refresh() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    if updating() {
        ONCE.call_once(write_fixtures);
    }
}

fn write_fixtures() {
    std::fs::create_dir_all(dir()).unwrap();
    let files = [
        (
            "photo-1.png",
            make_photo(600, 400, ["#3E6FA8", "#F2B66D"], (430.0, 120.0, 60.0)),
        ),
        (
            "photo-2.png",
            make_photo(400, 600, ["#5B3E7A", "#F28C6D"], (120.0, 200.0, 70.0)),
        ),
        ("album.json", album_to_json(&scenes::album())),
        ("cover.json", album_to_json(&cover_view())),
        (
            "crop-cases.json",
            serde_json::to_vec_pretty(&crop_cases()).unwrap(),
        ),
        (
            "text-cases.json",
            serde_json::to_vec_pretty(&text_cases(&fonts())).unwrap(),
        ),
        (
            "manifest.json",
            serde_json::to_vec_pretty(&json!({
                "pxPerMm": PX_PER_MM,
                "photos": { "1": "photo-1.png", "2": "photo-2.png" },
                "ownFonts": { "family": OWN_FAMILY, "files": OWN_FILES.into_iter().collect::<BTreeMap<_, _>>() },
                "goldens": (0..scenes::NAMES.len()).map(golden_name).collect::<Vec<_>>(),
                "cover": { "album": "cover.json", "golden": COVER_GOLDEN },
            }))
            .unwrap(),
        ),
    ];
    for (name, bytes) in files {
        std::fs::write(dir().join(name), bytes).unwrap();
    }
}

#[test]
fn the_committed_album_matches_the_scenes() {
    refresh();
    let committed = std::fs::read(dir().join("album.json")).expect("fixtures/render/album.json");
    assert_eq!(
        album_from_json(&committed).unwrap(),
        scenes::album(),
        "the scenes changed: run with UPDATE_GOLDENS=1 and review the new goldens"
    );
    let cover = std::fs::read(dir().join("cover.json")).expect("fixtures/render/cover.json");
    assert_eq!(
        album_from_json(&cover).unwrap(),
        cover_view(),
        "the cover changed: run with UPDATE_GOLDENS=1 and review cover.png"
    );
}

#[test]
fn crop_cases_match_the_placement_code() {
    refresh();
    let committed: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir().join("crop-cases.json")).unwrap()).unwrap();
    assert!(
        close(&committed, &crop_cases()),
        "crop-cases.json is out of date: run with UPDATE_GOLDENS=1"
    );
}

/// Equal JSON, with numbers equal to 1e-9 (JSON text rounds the last digit).
fn close(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    use serde_json::Value::{Array, Number, Object};
    match (a, b) {
        (Number(x), Number(y)) => (x.as_f64().unwrap() - y.as_f64().unwrap()).abs() < 1e-9,
        (Array(x), Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(x, y)| close(x, y)),
        (Object(x), Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| close(v, w)))
        }
        _ => a == b,
    }
}

#[test]
fn text_cases_match_the_layout_code() {
    refresh();
    let committed: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir().join("text-cases.json")).unwrap()).unwrap();
    let measured = text_cases(&fonts());
    let (a, b) = (committed.as_array().unwrap(), measured.as_array().unwrap());
    assert_eq!(
        a.len(),
        b.len(),
        "text-cases.json is out of date: run with UPDATE_GOLDENS=1"
    );
    for (c, m) in a.iter().zip(b) {
        for k in ["heightMm", "widthMm"] {
            let d = (c[k].as_f64().unwrap() - m[k].as_f64().unwrap()).abs();
            assert!(d < 0.01, "text {} {k}: {c} vs {m}", c["id"]);
        }
        assert_eq!(c["lines"], m["lines"], "text {}", c["id"]);
    }
}

/// The parity album's cover as both renderers draw it.
fn cover_view() -> album_doc::Album {
    scenes::album()
        .cover_view()
        .expect("the parity album has a cover")
}

const COVER_GOLDEN: &str = "cover.png";

#[test]
fn skia_matches_the_goldens() {
    refresh();
    let album = scenes::album();
    let cover = cover_view();
    let photos = photos();
    let fonts = fonts();
    let mut drawn: Vec<(&album_doc::Album, usize, String)> = (0..album.spreads.len())
        .map(|i| (&album, i, golden_name(i)))
        .collect();
    drawn.push((&cover, 0, COVER_GOLDEN.into()));
    for (album, index, name) in drawn {
        let image = render_spread(album, index, PX_PER_MM, &photos, &fonts).unwrap();
        let path = dir().join(name);
        if updating() {
            std::fs::write(&path, encode_png(&image).unwrap()).unwrap();
        }
        let golden = Image::from_encoded(Data::new_copy(&std::fs::read(&path).unwrap()))
            .unwrap_or_else(|| panic!("{} decodes", path.display()));
        assert_eq!(
            golden.dimensions(),
            image.dimensions(),
            "{}",
            path.display()
        );
        let (w, h) = (image.width() as usize, image.height() as usize);
        let score = ssim(
            &rgba_pixels(&image).unwrap(),
            &rgba_pixels(&golden).unwrap(),
            w,
            h,
        );
        assert!(
            score >= MIN_SSIM,
            "{}: SSIM {score:.5} < {MIN_SSIM}",
            path.display()
        );
    }
}

/// Every way out of the app (export, PDF, proof, carousel, contact sheet) draws through here.
#[test]
fn sample_words_are_never_drawn() {
    let index = scenes::NAMES
        .iter()
        .position(|n| *n == "text-latin")
        .unwrap();
    let mut album = scenes::album();
    let fonts = fonts();
    let drawn = |album: &album_doc::Album| {
        let image = render_spread(album, index, PX_PER_MM, &album_render::NoImages, &fonts);
        rgba_pixels(&image.unwrap()).unwrap()
    };
    let with_words = drawn(&album);
    let mut bare = album.clone();
    bare.spreads[index]
        .elements
        .retain(|e| !matches!(e, Element::Text(_)));
    let without = drawn(&bare);
    assert!(with_words != without);
    for e in &mut album.spreads[index].elements {
        if let Element::Text(t) = e {
            t.sample = true;
        }
    }
    assert!(drawn(&album) == without, "sample words left ink");
}
