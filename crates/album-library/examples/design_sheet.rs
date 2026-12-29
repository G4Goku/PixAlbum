//! Draws the album designs with the sample photos, each in the shape of the album it comes from,
//! to look at beside one another: one PNG a design, sample words included.
//!
//! `cargo run -p album-library --example design_sheet -- <out folder> [id prefix] [width px]`

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use album_catalog::Catalog;
use album_doc::{
    Album, Edit, Element, NewAlbum, PhotoFrame, PhotoRef, Rect, Size, apply, builtin_presets,
};
use album_imaging::sample::sample_photo;
use album_layout::Library;
use album_library::{CachedImage, SpreadColors, apply_layout, cache_path};
use album_render::{Fonts, Image, Images, encode_png, render_spread};

/// Spread sizes in inches, by the first letter of the designs' ids.
const SPREADS: [(char, f64, f64); 6] = [
    ('a', 24.0, 16.0),
    ('b', 30.0, 12.0),
    ('c', 30.0, 12.0),
    ('d', 30.0, 12.0),
    ('e', 32.0, 12.0),
    ('f', 24.0, 15.0),
];
const PHOTOS: u32 = 30;
/// The longer side the photos are drawn from, in pixels.
const EDGE: u32 = 900;

struct Shots(HashMap<u32, Image>);

impl Images for Shots {
    fn image(&self, photo: u32) -> Option<Image> {
        self.0.get(&photo).cloned()
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().expect("give a folder for the pictures"));
    let prefix = args.get(1).map_or("", String::as_str);
    let width: f64 = args.get(2).map_or(900.0, |w| w.parse().expect("a width"));
    std::fs::create_dir_all(&out).expect("the folder is made");
    let cache = out.join("thumbs");
    let shots = Shots((1..=PHOTOS).map(|id| (id, shot(id, &cache))).collect());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts");
    let fonts = Fonts::load(&root).expect("the bundled fonts load");
    let colors = SpreadColors::new(cache);
    let catalog = Catalog::open_in_memory().expect("a catalog opens");
    let designs = Library::album_designs().layouts();
    let mut n = 0;
    for (i, design) in designs.iter().enumerate() {
        if !design.id.starts_with(prefix) {
            continue;
        }
        let mut album = album(&design.id);
        // A run of neighbours from the shoot, so every design does not open with the same ones.
        let photos: Vec<u32> = (0..design.photos as u32)
            .map(|k| (i as u32 * 5 + k) % PHOTOS + 1)
            .collect();
        let spread = album.spreads[0].id;
        let elements = photos.iter().map(|&id| frame(id)).collect();
        apply(&mut album, &Edit::AddElements { spread, elements }).expect("photos go in");
        match apply_layout(
            &catalog,
            &album,
            spread,
            &design.id,
            &[],
            None,
            Some(&colors),
        ) {
            Ok(edit) => apply(&mut album, &edit).expect("the design applies"),
            Err(err) => {
                println!("{}: {err}", design.id);
                continue;
            }
        };
        for e in &mut album.spreads[0].elements {
            if let Element::Text(t) = e {
                t.sample = false; // drawn here, to see where words go
            }
        }
        let ppm = width / album.preset.spread_with_bleed().w;
        let image = render_spread(&album, 0, ppm as f32, &shots, &fonts).expect("it draws");
        let png = encode_png(&image).expect("it encodes");
        std::fs::write(out.join(format!("{}.png", design.id)), png).expect("it saves");
        n += 1;
    }
    println!("{n} designs in {}", out.display());
}

/// A sample photo, small, kept where the app would have cached its thumbnail.
fn shot(id: u32, cache: &Path) -> Image {
    let path = cache_path(cache, &fp(id), CachedImage::Thumb);
    let jpeg = std::fs::read(&path).unwrap_or_else(|_| {
        let photo = image::load_from_memory(&sample_photo(id as usize - 1).jpeg)
            .expect("a sample photo decodes")
            .thumbnail(EDGE, EDGE);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("the cache is made");
        photo.save(&path).expect("the thumbnail saves");
        std::fs::read(&path).expect("the thumbnail reads")
    });
    album_render::decode(&jpeg).expect("a thumbnail decodes")
}

fn fp(id: u32) -> String {
    format!("sample{id:02}")
}

fn frame(id: u32) -> Element {
    let rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 90.0,
        h: 60.0,
    };
    let mut f = PhotoFrame::new(0, rect);
    f.photo = Some(PhotoRef { id, fp: fp(id) });
    Element::Photo(f)
}

fn album(design: &str) -> Album {
    let (_, w, h) = SPREADS
        .into_iter()
        .find(|(letter, ..)| design.starts_with(*letter))
        .expect("the design is from an album listed here");
    let mut preset = builtin_presets()
        .iter()
        .find(|p| p.id == "square-12")
        .expect("a preset")
        .clone();
    preset.page = Size {
        w: w * 25.4 / 2.0,
        h: h * 25.4,
    };
    let spec = NewAlbum {
        name: "Designs".into(),
        event: "wedding".into(),
        style: "minimal-classic".into(),
        preset,
        spreads: 1,
    };
    Album::new("designs".into(), spec, 0.0).expect("an album")
}
