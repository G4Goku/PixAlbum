//! A photo frame drawn on its own, for the export's colour-consistency check.

use std::collections::HashMap;

use album_doc::{Adjust, PhotoFrame, PhotoRef, Rect, Shadow, Stroke};
use album_render::{Image, Images, render_frame_alone, rgba_pixels};
use skia_safe::{Color, surfaces};

struct Photos(HashMap<u32, Image>);

impl Images for Photos {
    fn image(&self, photo: u32) -> Option<Image> {
        self.0.get(&photo).cloned()
    }
}

fn solid(color: Color) -> Image {
    let mut surface = surfaces::raster_n32_premul((40, 30)).unwrap();
    surface.canvas().clear(color);
    surface.image_snapshot()
}

fn frame(photo: u32) -> PhotoFrame {
    let mut f = PhotoFrame::new(
        1,
        Rect {
            x: 50.0,
            y: 20.0,
            w: 40.0,
            h: 30.0,
        },
    );
    f.photo = Some(PhotoRef {
        id: photo,
        fp: String::new(),
    });
    f
}

fn grey() -> Photos {
    Photos(HashMap::from([(7, solid(Color::from_rgb(128, 128, 128)))]))
}

fn pixel(image: &Image, x: usize, y: usize) -> [u8; 4] {
    let px = rgba_pixels(image).unwrap();
    let at = (y * image.width() as usize + x) * 4;
    [px[at], px[at + 1], px[at + 2], px[at + 3]]
}

#[test]
fn the_frame_alone_is_its_photo_upright_without_border_or_shadow() {
    let mut f = frame(7);
    f.rotation = 30.0;
    f.opacity = 0.4;
    f.border = Some(Stroke {
        width_mm: 3.0,
        color: "#ff0000".into(),
    });
    f.shadow = Some(Shadow {
        dx_mm: 2.0,
        dy_mm: 2.0,
        blur_mm: 2.0,
        color: "#000000".into(),
        opacity: 1.0,
    });
    let image = render_frame_alone(&f, 2.0, &grey()).unwrap();
    assert_eq!((image.width(), image.height()), (80, 60));
    for (x, y) in [(0, 0), (79, 0), (0, 59), (79, 59), (40, 30)] {
        assert_eq!(pixel(&image, x, y), [128, 128, 128, 255], "at {x},{y}");
    }
}

#[test]
fn rounded_corners_and_empty_bands_are_transparent() {
    let mut f = frame(7);
    f.radius_mm = 10.0;
    let image = render_frame_alone(&f, 2.0, &grey()).unwrap();
    assert_eq!(pixel(&image, 0, 0)[3], 0);
    assert_eq!(pixel(&image, 40, 30)[3], 255);
    let mut fit = frame(7);
    fit.rect.w = 80.0;
    fit.crop.zoom = 0.5;
    let image = render_frame_alone(&fit, 1.0, &grey()).unwrap();
    assert_eq!(pixel(&image, 1, 15)[3], 0, "a band beside the fitted photo");
}

#[test]
fn adjustments_show_in_the_frame_alone() {
    let mut f = frame(7);
    f.adjust = Some(Adjust {
        warmth: 100.0,
        ..Adjust::default()
    });
    let [r, _, b, _] = pixel(&render_frame_alone(&f, 1.0, &grey()).unwrap(), 20, 15);
    assert!(r > b + 20, "warmer: {r} vs {b}");
}

#[test]
fn no_photo_or_no_image_draws_nothing() {
    assert!(render_frame_alone(&PhotoFrame::new(1, frame(7).rect), 1.0, &grey()).is_none());
    assert!(render_frame_alone(&frame(8), 1.0, &grey()).is_none());
}
