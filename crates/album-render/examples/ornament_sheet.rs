//! A review sheet of the ornaments: each one flat on cream, then in gold, rose gold and silver on
//! a dark ground, and a film strip at two lengths. For checking the art after `make_ornaments`.
//!
//! `cargo run -p album-render --example ornament_sheet -- <out.png> [px_per_mm]`

use album_doc::{
    Album, Background, Element, Foil, NewAlbum, OrnamentKind, Rect, Shape, Size, builtin_presets,
    ornaments,
};
use album_render::{Fonts, NoImages, encode_png, render_spread};

const CELL: f64 = 34.0;
const ART: f64 = 30.0;

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "ornament-sheet.png".into());
    let px: f32 = args.next().and_then(|v| v.parse().ok()).unwrap_or(8.0);
    let cat = ornaments();
    let arts: Vec<_> = cat
        .ornaments
        .iter()
        .filter(|o| o.kind == OrnamentKind::Art)
        .collect();
    let strips: Vec<_> = cat
        .ornaments
        .iter()
        .filter(|o| o.kind == OrnamentKind::Strip)
        .collect();
    let cols = arts.len() as f64;
    let rows = 4.0;
    let mut preset = builtin_presets()[0].clone();
    preset.page = Size {
        w: cols * CELL / 2.0,
        h: rows * CELL + 12.0 + 14.0 * strips.len() as f64,
    };
    preset.bleed_mm = 0.0;
    let spec = NewAlbum {
        name: "Ornaments".into(),
        event: "other".into(),
        style: "minimal-classic".into(),
        preset,
        spreads: 1,
    };
    let mut album = Album::new("ornament".into(), spec, 0.0).expect("album");
    let mut elements = Vec::new();
    let mut ground = Shape::new(
        album.take_id(),
        Rect {
            x: 0.0,
            y: CELL,
            w: cols * CELL,
            h: 3.0 * CELL,
        },
        album_doc::ShapeKind::Rectangle,
    );
    ground.fill = Some("#1E1E1E".into());
    elements.push(Element::Shape(ground));
    let finishes = [
        None,
        Some(Foil::Gold),
        Some(Foil::RoseGold),
        Some(Foil::Silver),
    ];
    for (row, foil) in finishes.into_iter().enumerate() {
        for (col, o) in arts.iter().enumerate() {
            let pad = (CELL - ART) / 2.0;
            let r = Rect {
                x: col as f64 * CELL + pad,
                y: row as f64 * CELL + pad,
                w: ART,
                h: ART,
            };
            let mut s = Shape::ornament(album.take_id(), r, &o.id, "#151417");
            s.foil = foil;
            elements.push(Element::Shape(s));
        }
    }
    for (i, o) in strips.iter().enumerate() {
        let y = rows * CELL + 6.0 + 14.0 * i as f64;
        let long = Rect {
            x: 4.0,
            y,
            w: cols * CELL * 0.6,
            h: 10.0,
        };
        let short = Rect {
            x: cols * CELL * 0.6 + 10.0,
            y: y + 2.0,
            w: cols * CELL * 0.4 - 14.0,
            h: 6.0,
        };
        elements.push(Element::Shape(Shape::ornament(
            album.take_id(),
            long,
            &o.id,
            "#151417",
        )));
        let mut gold = Shape::ornament(album.take_id(), short, &o.id, "#151417");
        gold.foil = Some(Foil::Gold);
        elements.push(Element::Shape(gold));
    }
    album.spreads[0].background = Background::Color {
        color: "#F4ECDF".into(),
    };
    album.spreads[0].elements = elements;
    let image = render_spread(&album, 0, px, &NoImages, &Fonts::none()).expect("render");
    std::fs::write(&out, encode_png(&image).expect("png")).expect("write");
    println!("wrote {out}");
}
