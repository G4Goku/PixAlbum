//! Builds a whole album from the sample photos and draws its spreads on sheets of eight, to look
//! at what Auto Build makes with the album designs.
//!
//! `cargo run -p album-library --example build_sheet -- <out folder> [preset] [style] [simple|half|creative] [photos] [seed] [words]`

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use album_doc::{Album, NewAlbum, PhotoRef, builtin_presets};
use album_imaging::sample::{SAMPLE_COUNT, sample_photo};
use album_layout::{BuildOptions, BuildPhoto, Library, Mix, PhotoInfo, build};
use album_library::{CachedImage, SpreadColors, cache_path};
use album_render::{Fonts, Image, Images, encode_png, render_spread};

/// The longer side the photos are drawn from, in pixels.
const EDGE: u32 = 700;
const COLUMNS: u32 = 2;
const ROWS: u32 = 4;
/// Between the spreads on a sheet, in pixels.
const GAP: u32 = 16;
const WIDTH: u32 = 760;

struct Shots(HashMap<u32, Image>);

impl Images for Shots {
    fn image(&self, photo: u32) -> Option<Image> {
        self.0.get(&photo).cloned()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize, default: &'static str| args.get(i).map_or(default, String::as_str);
    let out = PathBuf::from(args.first().expect("give a folder for the pictures"));
    let designs = match arg(3, "creative") {
        "creative" => Mix::Creative,
        "half" => Mix::Mixed,
        _ => Mix::Simple,
    };
    let count: u32 = arg(4, "120").parse().expect("a number of photos");
    let seed: u64 = arg(5, "1").parse().expect("a seed");
    std::fs::create_dir_all(&out).expect("the folder is made");
    let cache = out.join("thumbs");

    let mut shots = HashMap::new();
    let mut sizes = Vec::new();
    for i in 0..SAMPLE_COUNT as u32 {
        let (image, size) = shot(i, &cache);
        sizes.push(size);
        for id in (1..=count).filter(|id| (id - 1) % SAMPLE_COUNT as u32 == i) {
            shots.insert(id, image.clone());
        }
    }
    // Four events two hours apart, the photos a minute apart.
    let per = count.div_ceil(4);
    let photos: Vec<BuildPhoto> = (1..=count)
        .map(|id| {
            let i = (id - 1) % SAMPLE_COUNT as u32;
            let (w, h) = sizes[i as usize];
            BuildPhoto {
                photo: PhotoRef { id, fp: fp(i) },
                taken_ms: Some(i64::from((id - 1) / per * 120 + id) * 60_000),
                info: PhotoInfo {
                    // As from a 24 MP camera.
                    width: if w >= h { 6000 } else { 6000 * w / h },
                    height: if w >= h { 6000 * h / w } else { 6000 },
                    ..PhotoInfo::default()
                },
            }
        })
        .collect();
    let preset = builtin_presets()
        .iter()
        .find(|p| p.id == arg(1, "sheet-12x36"))
        .expect("a preset there is");
    let spec = NewAlbum {
        name: "Built".into(),
        event: "other".into(),
        style: arg(2, "minimal-classic").into(),
        preset: preset.clone(),
        spreads: 1,
    };
    let base = Album::new("built".into(), spec, 0.0).expect("an album");
    let options = BuildOptions {
        seed,
        designs,
        words: arg(6, "") == "words",
        ..BuildOptions::default()
    };
    let colors = SpreadColors::new(cache);
    let look = |refs: &[Option<PhotoRef>], tokens: &_| colors.look(refs, tokens);
    let built =
        build(&base, &photos, &options, Library::builtin(), Some(&look)).expect("it builds");
    built.album.check().expect("a valid album");

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    let fonts = Fonts::load(&root).expect("the bundled fonts load");
    let size = preset.spread_with_bleed();
    let ppm = f64::from(WIDTH) / size.w;
    let cell = (WIDTH + GAP, (size.h * ppm).ceil() as u32 + GAP);
    let per_sheet = (COLUMNS * ROWS) as usize;
    let shots = Shots(shots);
    for (n, reports) in built.spreads.chunks(per_sheet).enumerate() {
        let mut sheet = image::RgbImage::from_pixel(
            cell.0 * COLUMNS + GAP,
            cell.1 * ROWS + GAP,
            image::Rgb([90, 90, 90]),
        );
        for (k, r) in reports.iter().enumerate() {
            let at = n * per_sheet + k;
            let drawn = render_spread(&built.album, at, ppm as f32, &shots, &fonts)
                .expect("the spread draws");
            let png = encode_png(&drawn).expect("it encodes");
            let spread = image::load_from_memory(&png).expect("it reads").to_rgb8();
            let (x, y) = (k as u32 % COLUMNS * cell.0, k as u32 / COLUMNS * cell.1);
            image::imageops::replace(&mut sheet, &spread, i64::from(x + GAP), i64::from(y + GAP));
            println!("{:>3} {:<32} {:>5.1}", at + 1, r.layout, r.score);
        }
        sheet
            .save(out.join(format!("sheet-{:02}.jpg", n + 1)))
            .expect("the sheet saves");
    }
    println!("{} spreads in {}", built.spreads.len(), out.display());
}

fn fp(i: u32) -> String {
    format!("sample{i:02}")
}

/// A sample photo, small, kept where the app would have cached its thumbnail, and its shape.
fn shot(i: u32, cache: &Path) -> (Image, (u32, u32)) {
    let path = cache_path(cache, &fp(i), CachedImage::Thumb);
    let jpeg = std::fs::read(&path).unwrap_or_else(|_| {
        let photo = image::load_from_memory(&sample_photo(i as usize).jpeg)
            .expect("a sample photo decodes")
            .thumbnail(EDGE, EDGE);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("the cache is made");
        photo.save(&path).expect("the thumbnail saves");
        std::fs::read(&path).expect("the thumbnail reads")
    });
    let image = album_render::decode(&jpeg).expect("a thumbnail decodes");
    let size = (image.width() as u32, image.height() as u32);
    (image, size)
}
