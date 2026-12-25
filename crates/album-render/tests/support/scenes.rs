//! The parity scenes: one small album whose spreads each exercise part of the renderer
//! specification. `goldens.rs` writes it to `fixtures/render/album.json`, renders the goldens
//! from it, and `packages/renderer` draws the same file with CanvasKit.

use album_doc::{
    Adjust, Album, Background, Crop, Element, NewAlbum, PhotoFrame, PhotoRef, Rect, Shadow, Shape,
    ShapeKind, Size, Stroke, TextAlign, TextBox, Texture, builtin_presets,
};

/// Each spread's file-name part, in album order.
pub const NAMES: [&str; 15] = [
    "shapes",
    "gradient",
    "frames-crop",
    "frames-style",
    "paper",
    "linen",
    "canvas",
    "speckle",
    "photo-background",
    "text-latin",
    "text-malayalam",
    "text-tamil",
    "text-devanagari",
    "text-bengali",
    "photo-adjust",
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

    fn text(&mut self, r: Rect, text: &str, font: &str, size_pt: f64) -> TextBox {
        TextBox::new(self.album.take_id(), r, text, font, size_pt)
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
    latin_text(&mut b);
    // Each Indian script golden: a bold title in its Noto family, a wrapped paragraph, and the
    // script in a Latin family, which falls back to the Noto family glyph by glyph.
    for (i, (font, title, body, names)) in [
        (
            "Noto Sans Malayalam",
            "വിവാഹ ക്ഷണം",
            "നിങ്ങളുടെ സാന്നിധ്യം ഞങ്ങളുടെ സന്തോഷം",
            "അനു & രാഹുൽ",
        ),
        (
            "Noto Sans Tamil",
            "திருமண அழைப்பிதழ்",
            "உங்கள் வருகை எங்கள் மகிழ்ச்சி",
            "அனு & ராகுல்",
        ),
        (
            "Noto Sans Devanagari",
            "शुभ विवाह",
            "आपकी उपस्थिति हमारे लिए सौभाग्य की बात होगी",
            "अनु & राहुल",
        ),
        (
            "Noto Sans Bengali",
            "শুভ বিবাহ",
            "আপনাদের উপস্থিতি আমাদের আনন্দ",
            "অনু & রাহুল",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let mut heading = b.text(rect(6.0, 5.0, 78.0, 14.0), title, font, 20.0);
        heading.weight = 700;
        heading.color = "#9C2F2F".into();
        let mut para = b.text(rect(8.0, 24.0, 60.0, 30.0), body, font, 12.0);
        para.line_height = 1.6;
        let mut mixed = b.text(rect(86.0, 14.0, 66.0, 14.0), names, "Lora", 18.0);
        mixed.align = TextAlign::Center;
        let mut turned = b.text(rect(92.0, 34.0, 56.0, 14.0), title, font, 14.0);
        turned.rotation = -6.0;
        turned.align = TextAlign::Right;
        turned.color = "#2F6F73".into();
        b.set(
            10 + i,
            color("#F7F1EB"),
            [heading, para, mixed, turned]
                .into_iter()
                .map(Element::Text)
                .collect(),
        );
    }
    // Photo adjustments: each control alone, then all together on a turned frame (export draws
    // that one with its cubic resampler).
    let base = Adjust::default();
    let looks = [
        (
            1,
            Adjust {
                exposure: 1.0,
                ..base
            },
        ),
        (
            2,
            Adjust {
                exposure: -1.0,
                ..base
            },
        ),
        (
            1,
            Adjust {
                contrast: 60.0,
                ..base
            },
        ),
        (
            2,
            Adjust {
                warmth: 60.0,
                ..base
            },
        ),
        (
            1,
            Adjust {
                warmth: -60.0,
                saturation: 40.0,
                ..base
            },
        ),
        (2, Adjust { mono: true, ..base }),
    ];
    let mut frames = Vec::new();
    for (i, (photo_id, adjust)) in looks.into_iter().enumerate() {
        let (col, row) = ((i % 3) as f64, (i / 3) as f64);
        let mut f = b.frame(
            rect(6.0 + 50.0 * col, 5.0 + 27.0 * row, 46.0, 23.0),
            photo_id,
            fill,
        );
        f.adjust = Some(adjust);
        frames.push(Element::Photo(f));
    }
    let mut mixed = b.frame(rect(60.0, 18.0, 40.0, 24.0), 1, fill);
    mixed.rotation = 8.0;
    mixed.border = stroke(0.8, "#F7F1EB");
    mixed.adjust = Some(Adjust {
        exposure: 0.4,
        contrast: 30.0,
        warmth: 25.0,
        saturation: -20.0,
        mono: false,
    });
    frames.push(Element::Photo(mixed));
    b.set(14, color("#1E1E1E"), frames);

    b.album.check().unwrap();
    b.album
}

/// Latin text: each family, bold, italic, the three alignments, wrapping, line and letter
/// spacing, rotation, opacity, a shadow, and a Malayalam word inside a Latin line.
fn latin_text(b: &mut Builder) {
    let mut names = b.text(
        rect(8.0, 5.0, 72.0, 14.0),
        "Anu & Rahul",
        "Playfair Display",
        28.0,
    );
    names.weight = 700;
    let mut script = b.text(
        rect(6.0, 19.0, 70.0, 14.0),
        "Forever begins today",
        "Great Vibes",
        26.0,
    );
    script.align = TextAlign::Center;
    script.color = "#9C2F2F".into();
    let mut story = b.text(
        rect(8.0, 34.0, 64.0, 24.0),
        "The day we promised each other the rest of our lives, with everyone we love around us.",
        "Lora",
        10.0,
    );
    story.italic = true;
    story.line_height = 1.5;
    let mut date = b.text(
        rect(88.0, 6.0, 64.0, 8.0),
        "Save the date",
        "Montserrat",
        10.0,
    );
    date.weight = 700;
    date.letter_spacing = 4.0;
    date.align = TextAlign::Center;
    let mut day = b.text(
        rect(88.0, 15.0, 64.0, 10.0),
        "12 February 2027",
        "Poppins",
        16.0,
    );
    day.align = TextAlign::Right;
    day.color = "#2F6F73".into();
    let mut love = b.text(
        rect(92.0, 28.0, 56.0, 14.0),
        "With love",
        "Cormorant Garamond",
        24.0,
    );
    love.rotation = -8.0;
    love.opacity = 0.8;
    love.italic = true;
    love.weight = 700;
    love.shadow = shadow(1.5);
    love.align = TextAlign::Center;
    let place = b.text(rect(88.0, 48.0, 64.0, 8.0), "Kochi, കൊച്ചി", "Poppins", 12.0);
    b.set(
        9,
        color("#FFFFFF"),
        [names, script, story, date, day, love, place]
            .into_iter()
            .map(Element::Text)
            .collect(),
    );
}
