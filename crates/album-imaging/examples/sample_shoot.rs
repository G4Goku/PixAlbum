//! Writes the sample project's photos (as the app makes them) to `<out>`, plus `contact.jpg`,
//! a small sheet of them all, for judging the art.
//!
//! `cargo run -p album-imaging --release --example sample_shoot -- <out>`

use std::fs;
use std::path::Path;

use album_imaging::sample::{SAMPLE_COUNT, sample_photo};
use image::imageops::FilterType;
use image::{GenericImage, RgbImage};

fn main() {
    let Some(out) = std::env::args().nth(1) else {
        eprintln!("usage: sample_shoot <out folder>");
        std::process::exit(2);
    };
    let out = Path::new(&out);
    fs::create_dir_all(out).expect("make the out folder");
    let (cell, cols) = (240u32, 8u32);
    let rows = (SAMPLE_COUNT as u32).div_ceil(cols);
    let mut sheet = RgbImage::from_pixel(cell * cols, cell * rows, image::Rgb([24, 22, 26]));
    let started = std::time::Instant::now();
    for i in 0..SAMPLE_COUNT {
        let photo = sample_photo(i);
        fs::write(out.join(&photo.name), &photo.jpeg).expect("write a photo");
        let thumb = image::load_from_memory(&photo.jpeg)
            .expect("decode")
            .resize(cell - 8, cell - 8, FilterType::Triangle)
            .to_rgb8();
        let (x, y) = ((i as u32 % cols) * cell, (i as u32 / cols) * cell);
        let (dx, dy) = ((cell - thumb.width()) / 2, (cell - thumb.height()) / 2);
        sheet
            .copy_from(&thumb, x + dx, y + dy)
            .expect("place a thumb");
    }
    println!("{SAMPLE_COUNT} photos in {:.1?}", started.elapsed());
    sheet
        .save(out.join("contact.jpg"))
        .expect("write the sheet");
}
