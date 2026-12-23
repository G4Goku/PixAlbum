//! The parity scenes: one small album whose spreads each exercise part of the renderer
//! specification. `goldens.rs` writes it to `fixtures/render/album.json`, renders the goldens
//! from it, and `packages/renderer` draws the same file with CanvasKit.

use album_doc::{
    Album, Background, Crop, Element, NewAlbum, PhotoFrame, PhotoRef, Rect, Shadow, Shape,
    ShapeKind, Size, Stroke, Texture, builtin_presets,
};

/// Each spread's file-name part, in album order.
pub const NAMES: [&str; 9] = [
    "shapes",
    "gradient",
    "frames-crop",
    "frames-style",
    "paper",
    "linen",
    "canvas",
    "speckle",
    "photo-background",
];

fn rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

fn stroke(width_mm: f64, color: &str) -> Option<Stroke> {
    Some(Stroke {
        width_mm,
        color: color.into(),
    })
}

fn shadow(blur_mm: f64) -> Option<Shadow> {
    Some(Shadow {
        dx_mm: 1.2,
        dy_mm: 1.6,
        blur_mm,
        color: "#1E1408".into(),
        opacity: 0.45,
    })
}

fn photo(id: u32) -> Option<PhotoRef> {
    Some(PhotoRef {
        id,
        fp: format!("parity-photo-{id}"),
    })
}

struct Builder {
    album: Album,
}

impl Builder {
    fn frame(&mut self, r: Rect, photo_id: u32, crop: Crop) -> PhotoFrame {
        let mut f = PhotoFrame::new(self.album.take_id(), r);
        f.photo = photo(photo_id);
        f.crop = crop;
        f
    }

    fn shape(&mut self, r: Rect, kind: ShapeKind) -> Shape {
        Shape::new(self.album.take_id(), r, kind)
    }

    fn set(&mut self, index: usize, background: Background, elements: Vec<Element>) {
        self.album.spreads[index].background = background;
        self.album.spreads[index].elements = elements;
    }
}

fn color(c: &str) -> Background {
    Background::Color { color: c.into() }
}

fn texture(texture: Texture) -> Background {
    Background::Texture {
        texture,
        color: "#F4ECDF".into(),
        ink: "#B9A584".into(),
        scale: 1.0,
    }
}

/// The parity album: two 80 × 60 mm pages per spread, 3 mm bleed.
pub fn album() -> Album {
    let mut preset = builtin_presets()[0].clone();
    preset.id = "parity".into();
    preset.name = "Parity 80 × 60".into();
    preset.page = Size { w: 80.0, h: 60.0 };
    preset.bleed_mm = 3.0;
    preset.safe_mm = 5.0;
    preset.gutter_mm = 4.0;
    let spec = NewAlbum {
        name: "Parity".into(),
        event: "other".into(),
        style: "minimal-classic".into(),
        preset,
        spreads: NAMES.len() as u32,
    };
    let album = Album::new("parity01".into(), spec, 1_798_000_000_000.0).unwrap();
    let mut b = Builder { album };
    let fill = Crop::default();

    // Shapes: fills, strokes, a corner radius, a rotation, a line.
    let mut card = b.shape(rect(8.0, 8.0, 50.0, 34.0), ShapeKind::Rectangle);
    card.fill = Some("#C9A24A".into());
    card.stroke = stroke(1.0, "#151417");
    card.radius_mm = 5.0;
    let mut disc = b.shape(rect(70.0, 10.0, 30.0, 40.0), ShapeKind::Ellipse);
    disc.fill = Some("#2F6F73".into());
    let mut ring = b.shape(rect(110.0, 6.0, 40.0, 40.0), ShapeKind::Ellipse);
    ring.stroke = stroke(2.0, "#9C2F2F");
    let mut tilted = b.shape(rect(118.0, 20.0, 26.0, 14.0), ShapeKind::Rectangle);
    tilted.fill = Some("#4A4E8C".into());
    tilted.rotation = 20.0;
    let mut line = b.shape(rect(10.0, 50.0, 140.0, 0.0), ShapeKind::Line);
    line.stroke = stroke(0.8, "#151417");
    b.set(
        0,
        color("#F7F1EB"),
        vec![
            Element::Shape(card),
            Element::Shape(disc),
            Element::Shape(ring),
            Element::Shape(tilted),
            Element::Shape(line),
        ],
    );

    // A gradient, a see-through shape, a shape with a shadow.
    let mut veil = b.shape(rect(20.0, 10.0, 60.0, 40.0), ShapeKind::Rectangle);
    veil.fill = Some("#FFFFFF".into());
    veil.opacity = 0.6;
    let mut lifted = b.shape(rect(95.0, 12.0, 45.0, 32.0), ShapeKind::Rectangle);
    lifted.fill = Some("#F7F1EB".into());
    lifted.radius_mm = 3.0;
    lifted.shadow = shadow(3.0);
    b.set(
        1,
        Background::Gradient {
            from: "#1E3A5F".into(),
            to: "#E8B26A".into(),
            angle: 135.0,
        },
        vec![Element::Shape(veil), Element::Shape(lifted)],
    );

    // Crops: fill both ways, fit, zoom with a moved centre.
    let portrait_frame = b.frame(rect(4.0, 6.0, 30.0, 48.0), 1, fill);
    let fit = b.frame(rect(40.0, 6.0, 36.0, 48.0), 1, Crop { zoom: 0.6, ..fill });
    let zoomed = b.frame(
        rect(84.0, 6.0, 34.0, 34.0),
        1,
        Crop {
            cx: 0.3,
            cy: 0.7,
            zoom: 1.8,
        },
    );
    let landscape_frame = b.frame(rect(122.0, 10.0, 34.0, 20.0), 2, fill);
    b.set(
        2,
        color("#FFFFFF"),
        vec![
            Element::Photo(portrait_frame),
            Element::Photo(fit),
            Element::Photo(zoomed),
            Element::Photo(landscape_frame),
        ],
    );

    // Frame styling: rotation, corner radius, border, shadow, opacity.
    let mut tilted = b.frame(rect(12.0, 8.0, 50.0, 36.0), 1, fill);
    tilted.rotation = 12.0;
    tilted.border = stroke(1.5, "#FFFFFF");
    tilted.shadow = shadow(2.5);
    let mut rounded = b.frame(rect(76.0, 8.0, 34.0, 44.0), 2, fill);
    rounded.radius_mm = 6.0;
    rounded.border = stroke(1.0, "#C9A24A");
    let mut faded = b.frame(rect(118.0, 14.0, 36.0, 30.0), 1, fill);
    faded.opacity = 0.7;
    faded.shadow = shadow(0.0);
    b.set(
        3,
        color("#E9E4DC"),
        vec![
            Element::Photo(tilted),
            Element::Photo(rounded),
            Element::Photo(faded),
        ],
    );

    // Each texture, with a frame on top so the scale is visible.
    for (i, t) in [
        Texture::Paper,
        Texture::Linen,
        Texture::Canvas,
        Texture::Speckle,
    ]
    .into_iter()
    .enumerate()
    {
        let f = b.frame(rect(100.0, 12.0, 44.0, 34.0), 1, fill);
        b.set(4 + i, texture(t), vec![Element::Photo(f)]);
    }

    // A faded photo background.
    let mut band = b.shape(rect(0.0, 40.0, 160.0, 12.0), ShapeKind::Rectangle);
    band.fill = Some("#151417".into());
    band.opacity = 0.5;
    b.set(
        8,
        Background::Image {
            photo: photo(2).unwrap(),
            crop: Crop {
                cx: 0.5,
                cy: 0.4,
                zoom: 1.3,
            },
            opacity: 0.55,
            color: "#FFFFFF".into(),
        },
        vec![Element::Shape(band)],
    );
    b.album.check().unwrap();
    b.album
}
