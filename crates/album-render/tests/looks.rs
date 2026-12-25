//! Project looks: `WithLooks` gives the renderer a project's own LUTs beside the built-ins.

#[path = "support/scenes.rs"]
mod scenes;

use std::collections::HashMap;
use std::path::Path;

use album_doc::{Element, Looks};
use album_render::{Fonts, Image, Images, WithLooks, render_spread, rgba_pixels};
use skia_safe::Data;

const PX_PER_MM: f32 = 4.0;

struct Photos(HashMap<u32, Image>);

impl Images for Photos {
    fn image(&self, photo: u32) -> Option<Image> {
        self.0.get(&photo).cloned()
    }
}

fn fixtures() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/render")
}

fn photos() -> Photos {
    let mut map = HashMap::new();
    for id in [1u32, 2] {
        let bytes = std::fs::read(fixtures().join(format!("photo-{id}.png"))).unwrap();
        map.insert(id, Image::from_encoded(Data::new_copy(&bytes)).unwrap());
    }
    Photos(map)
}

/// A 2³ cube: `f` maps each corner (0 or 1 a channel) to its colour.
fn cube(f: impl Fn(f32) -> f32) -> String {
    let mut text = String::from("LUT_3D_SIZE 2\n");
    for b in [0.0, 1.0] {
        for g in [0.0, 1.0] {
            for r in [0.0f32, 1.0] {
                text.push_str(&format!("{} {} {}\n", f(r), f(g), f(b)));
            }
        }
    }
    text
}

/// The colour at the middle of spread 16's first frame.
fn middle(images: &dyn Images, look: &str) -> [u8; 3] {
    let mut album = scenes::album();
    let spread = &mut album.spreads[15];
    let Element::Photo(f) = &mut spread.elements[0] else {
        panic!("a photo frame first")
    };
    f.adjust.as_mut().unwrap().look = Some(look.into());
    let fonts =
        Fonts::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts")).unwrap();
    let image = render_spread(&album, 15, PX_PER_MM, images, &fonts).unwrap();
    let px = rgba_pixels(&image).unwrap();
    // The frame is 46 × 23 mm at (6, 5) on the page; the bleed is 3 mm.
    let (x, y) = (
        ((3.0 + 6.0 + 23.0) * PX_PER_MM) as usize,
        ((3.0 + 5.0 + 11.5) * PX_PER_MM) as usize,
    );
    let at = (y * image.width() as usize + x) * 4;
    [px[at], px[at + 1], px[at + 2]]
}

#[test]
fn a_project_look_draws_through_with_looks() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("night.cube"), cube(|v| 1.0 - v)).unwrap();
    std::fs::write(dir.path().join("same.cube"), cube(|v| v)).unwrap();
    let looks = Looks::load(dir.path());
    let photos = photos();
    let with = WithLooks {
        images: &photos,
        looks: &looks,
    };
    // Without the project's looks the frame draws as if it had none.
    let plain = middle(&photos, "night");
    assert_eq!(middle(&photos, "same"), plain);
    let same = middle(&with, "same");
    let night = middle(&with, "night");
    for i in 0..3 {
        assert!(
            same[i].abs_diff(plain[i]) <= 1,
            "{same:?} against {plain:?}"
        );
        assert!(
            night[i].abs_diff(255 - plain[i]) <= 2,
            "{night:?} is not the inverse of {plain:?}"
        );
    }
    // Built-ins still come through.
    assert_ne!(middle(&with, "sepia"), plain);
}
