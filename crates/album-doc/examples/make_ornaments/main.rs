//! Writes PixAlbum's ornaments to `assets/ornaments/ornaments.json`: vector art built from our
//! own geometry below (circles, lenses, ribbons along curves, stars, mirrors), and the foil
//! colours. Both renderers read the committed file.
//!
//! `cargo run -p album-doc --example make_ornaments`

mod film;
mod floral;
mod geom;
mod mandala;

use std::path::Path;

use serde_json::{Value, json};

struct Entry {
    id: &'static str,
    name: &'static str,
    pack: &'static str,
    kind: &'static str,
    view: [f64; 2],
    d: fn() -> String,
}

const fn art(
    id: &'static str,
    name: &'static str,
    pack: &'static str,
    view: [f64; 2],
    d: fn() -> String,
) -> Entry {
    Entry {
        id,
        name,
        pack,
        kind: "art",
        view,
        d,
    }
}

const fn strip(id: &'static str, name: &'static str, view: [f64; 2], d: fn() -> String) -> Entry {
    Entry {
        id,
        name,
        pack: "film",
        kind: "strip",
        view,
        d,
    }
}

const SQUARE: [f64; 2] = [100.0, 100.0];

const ENTRIES: [Entry; 12] = [
    art(
        "lotus-mandala",
        "Lotus mandala",
        "mandala",
        SQUARE,
        mandala::lotus,
    ),
    art(
        "sun-mandala",
        "Sun mandala",
        "mandala",
        SQUARE,
        mandala::sun,
    ),
    art(
        "star-rangoli",
        "Star rangoli",
        "mandala",
        SQUARE,
        mandala::star_rangoli,
    ),
    art(
        "paisley-ring",
        "Paisley ring",
        "mandala",
        SQUARE,
        mandala::paisley_ring,
    ),
    art(
        "vine-corner",
        "Vine corner",
        "floral",
        SQUARE,
        floral::vine_corner,
    ),
    art(
        "fern-corner",
        "Fern corner",
        "floral",
        SQUARE,
        floral::fern_corner,
    ),
    art(
        "scroll-divider",
        "Scroll divider",
        "floral",
        [200.0, 30.0],
        floral::scroll_divider,
    ),
    art(
        "leaf-divider",
        "Leaf divider",
        "floral",
        [200.0, 24.0],
        floral::leaf_divider,
    ),
    art(
        "leaf-wreath",
        "Leaf wreath",
        "floral",
        SQUARE,
        floral::leaf_wreath,
    ),
    strip("film-35mm", "35 mm film", [38.0, 35.0], film::film_35mm),
    strip(
        "sprocket-edge",
        "Sprocket edge",
        [4.75, 6.0],
        film::sprocket_edge,
    ),
    strip("frame-rule", "Frame rule", [24.0, 6.0], film::frame_rule),
];

fn main() {
    let ornaments: Vec<Value> = ENTRIES
        .iter()
        .map(|e| {
            json!({
                "id": e.id,
                "name": e.name,
                "pack": e.pack,
                "kind": e.kind,
                "view": e.view,
                "d": (e.d)(),
            })
        })
        .collect();
    let doc = json!({
        "foils": {
            "gold": ["#8A6A2A", "#C9A24A", "#F3E2A0"],
            "roseGold": ["#8E5A4A", "#C98B78", "#F2CDBF"],
            "silver": ["#6E7377", "#B8BEC2", "#F1F3F4"],
        },
        "ornaments": ornaments,
    });
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/ornaments");
    std::fs::create_dir_all(&dir).expect("make assets/ornaments");
    let text = serde_json::to_string_pretty(&doc).expect("json") + "\n";
    std::fs::write(dir.join("ornaments.json"), &text).expect("write ornaments.json");
    println!("wrote {} ornaments, {} bytes", ENTRIES.len(), text.len());
}
