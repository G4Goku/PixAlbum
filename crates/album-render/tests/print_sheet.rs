//! Printable contact sheets against goldens (`fixtures/render/contact/{spreads,photos}.png`;
//! refresh with `UPDATE_GOLDENS=1 cargo test -p album-render --test print_sheet` and look at
//! them before committing).

#[path = "support/scenes.rs"]
mod scenes;

use std::collections::HashMap;
use std::path::Path;

use album_render::{
    Cell, Fonts, Images, PageLayout, PageText, Paper, draw_page, encode_png, page_layout, picture,
    picture_width, render_trimmed, rgba_pixels, ssim::ssim,
};
use skia_safe::{Color, Data, Image, surfaces};

struct Photos(HashMap<u32, Image>);

impl Images for Photos {
    fn image(&self, photo: u32) -> Option<Image> {
        self.0.get(&photo).cloned()
    }
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn photos() -> Photos {
    let mut map = HashMap::new();
    for id in [1u32, 2] {
        let file = root().join(format!("../../fixtures/render/photo-{id}.png"));
        let bytes = std::fs::read(file).unwrap();
        map.insert(id, Image::from_encoded(Data::new_copy(&bytes)).unwrap());
    }
    Photos(map)
}

/// Draws the page at 108 dpi and compares it with its golden.
fn check(name: &str, layout: &PageLayout, cells: &[Cell], text: &PageText) {
    let fonts = Fonts::load(&root().join("../../assets/fonts")).unwrap();
    let scale = 1.5;
    let (w, h) = (
        (layout.width * scale).round() as i32,
        (layout.height * scale).round() as i32,
    );
    let mut surface = surfaces::raster_n32_premul((w, h)).unwrap();
    surface.canvas().clear(Color::WHITE);
    surface.canvas().scale((scale, scale));
    draw_page(surface.canvas(), layout, text, cells, &fonts);
    let got = surface.image_snapshot();
    let path = root().join(format!("../../fixtures/render/contact/{name}.png"));
    if std::env::var_os("UPDATE_GOLDENS").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, encode_png(&got).unwrap()).unwrap();
    }
    let want = Image::from_encoded(Data::new_copy(&std::fs::read(&path).unwrap())).unwrap();
    assert_eq!(got.dimensions(), want.dimensions());
    let score = ssim(
        &rgba_pixels(&got).unwrap(),
        &rgba_pixels(&want).unwrap(),
        w as usize,
        h as usize,
    );
    assert!(score >= 0.995, "{name}: SSIM {score:.5}");
}

#[test]
fn a_page_of_spreads_matches_its_golden() {
    let album = scenes::album();
    let trim = album.preset.spread();
    let aspect = (trim.w / trim.h) as f32;
    let layout = page_layout(Paper::A4, aspect, 8);
    let fonts = Fonts::load(&root().join("../../assets/fonts")).unwrap();
    let width = picture_width(layout.cells[0], aspect);
    let cells: Vec<Cell> = (0..5)
        .map(|i| {
            let drawn = render_trimmed(&album, i, width, &photos(), &fonts).unwrap();
            Cell {
                label: format!("Spread {}", i + 1),
                picture: Some(picture(&drawn, layout.cells[i]).unwrap()),
            }
        })
        .collect();
    let text = PageText {
        title: "Meera & Arjun",
        studio: Some("Studio Lumen"),
        page: 1,
        pages: 2,
    };
    check("spreads", &layout, &cells, &text);
}

#[test]
fn a_page_of_photos_matches_its_golden() {
    let layout = page_layout(Paper::A4, 1.0, 20);
    let photos = photos();
    let names = [
        "IMG_0401.jpg",
        "DSC_2210.JPG",
        // Made smaller to fit, then a Malayalam name through the font fallbacks.
        "2026-06-14 Meera Arjun ceremony 0042-Edit.jpg",
        "കല്യാണം_12.jpg",
        "IMG_0405.jpg",
    ];
    let cells: Vec<Cell> = names
        .iter()
        .enumerate()
        .map(|(i, name)| Cell {
            label: (*name).to_owned(),
            // The last one has no preview yet.
            picture: photos
                .image(if i % 2 == 0 { 1 } else { 2 })
                .filter(|_| i != 4)
                .map(|p| picture(&p, layout.cells[i]).unwrap()),
        })
        .collect();
    let text = PageText {
        title: "Meera & Arjun photos",
        studio: None,
        page: 1,
        pages: 1,
    };
    check("photos", &layout, &cells, &text);
}
