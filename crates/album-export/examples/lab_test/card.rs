//! The test card and the sheet around it, as album elements in millimetres.

use album_doc::{Album, Element, PhotoFrame, PhotoRef, Rect, Shape, ShapeKind, Stroke, TextBox};
use album_export::lab::Lab;
use album_export::profiles::{RgbSpace, from_lab};

use crate::pictures::hsv;
use crate::{GRADIENT, STAR};

const INK: &str = "#151417";
const NOTE: &str = "#5A5860";
/// The card: a 12 × 8 in print.
pub const CARD: (f64, f64) = (304.8, 203.2);

struct Sheet {
    elements: Vec<Element>,
    next: u32,
}

impl Sheet {
    fn id(&mut self) -> u32 {
        self.next += 1;
        self.next
    }

    fn rect(&mut self, x: f64, y: f64, w: f64, h: f64, fill: &str) {
        let mut s = Shape::new(self.id(), Rect { x, y, w, h }, ShapeKind::Rectangle);
        s.fill = Some(fill.into());
        self.elements.push(Element::Shape(s));
    }

    fn outline(&mut self, r: Rect, width_mm: f64, color: &str) {
        let mut s = Shape::new(self.id(), r, ShapeKind::Rectangle);
        s.stroke = Some(Stroke {
            width_mm,
            color: color.into(),
        });
        self.elements.push(Element::Shape(s));
    }

    #[expect(clippy::too_many_arguments, reason = "a text box is all of these")]
    fn text(&mut self, x: f64, y: f64, w: f64, text: &str, font: &str, pt: f64, color: &str) {
        let h = pt * 0.3528 * 1.35;
        let mut t = TextBox::new(self.id(), Rect { x, y, w, h }, text, font, pt);
        t.color = color.into();
        self.elements.push(Element::Text(t));
    }

    fn note(&mut self, x: f64, y: f64, w: f64, text: &str) {
        self.text(x, y, w, text, "Poppins", 6.5, NOTE);
    }

    fn photo(&mut self, r: Rect, photo: u32) {
        let mut f = PhotoFrame::new(self.id(), r);
        f.photo = Some(PhotoRef {
            id: photo,
            fp: String::new(),
        });
        self.elements.push(Element::Photo(f));
    }
}

fn hex([r, g, b]: [f64; 3]) -> String {
    let c = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02X}{:02X}{:02X}", c(r), c(g), c(b))
}

fn grey(l: f64) -> String {
    hex(from_lab(&RgbSpace::Srgb.profile(), &[Lab::new(l, 0.0, 0.0)])[0])
}

/// The test card, 304.8 × 203.2 mm, with its top-left corner at (`ox`, `oy`).
fn card(s: &mut Sheet, ox: f64, oy: f64, what: &str) {
    let (l, w) = (ox + 12.0, CARD.0 - 24.0);
    s.text(
        l,
        oy + 9.0,
        170.0,
        "PixAlbum lab test print",
        "Poppins",
        18.0,
        INK,
    );
    s.text(l, oy + 18.5, 170.0, what, "Poppins", 8.0, NOTE);
    // Scale bars: 100 mm and 4 in, ticks every 10 mm and every inch.
    for (row, (len, step, label)) in [(100.0, 10.0, "100 mm"), (101.6, 25.4, "4 in")]
        .into_iter()
        .enumerate()
    {
        let (x, y) = (ox + CARD.0 - 12.0 - 101.6, oy + 10.0 + row as f64 * 8.0);
        s.rect(x, y + 2.5, len, 0.4, INK);
        let ticks = (len / step).round() as u32;
        for k in 0..=ticks {
            s.rect(x + f64::from(k) * step - 0.15, y + 1.0, 0.3, 3.4, INK);
        }
        s.note(x + len + 1.5, y + 0.8, 12.0, label);
    }
    s.note(
        ox + CARD.0 - 113.6,
        oy + 25.0,
        101.6,
        "Measure these: they should be exact.",
    );

    s.note(
        l,
        oy + 29.0,
        w,
        "Grey steps, L* 0 to 100: each step looks evenly lighter.",
    );
    let step = w / 11.0;
    for k in 0..11 {
        let x = l + f64::from(k) * step;
        s.rect(x, oy + 33.5, step, 16.0, &grey(f64::from(k) * 10.0));
        s.note(x + 1.0, oy + 50.0, step, &format!("L* {}", k * 10));
    }
    let ramp = Rect {
        x: l,
        y: oy + 33.5,
        w,
        h: 16.0,
    };
    s.outline(ramp, 0.2, &grey(80.0));

    let half = w / 2.0 - 3.0;
    s.note(
        l,
        oy + 56.5,
        half,
        "Shadow detail: six squares, L* 2 to 12, on black.",
    );
    s.note(
        l + half + 6.0,
        oy + 56.5,
        half,
        "Highlight detail: six squares, L* 98 to 88, on white.",
    );
    s.rect(l, oy + 61.0, half, 16.0, &grey(0.0));
    s.outline(
        Rect {
            x: l + half + 6.0,
            y: oy + 61.0,
            w: half,
            h: 16.0,
        },
        0.2,
        &grey(80.0),
    );
    for k in 0..6 {
        let x = 4.0 + f64::from(k) * (half - 8.0) / 6.0;
        s.rect(
            l + x,
            oy + 64.0,
            10.0,
            10.0,
            &grey(2.0 + 2.0 * f64::from(k)),
        );
        s.rect(
            l + half + 6.0 + x,
            oy + 64.0,
            10.0,
            10.0,
            &grey(98.0 - 2.0 * f64::from(k)),
        );
    }

    s.note(
        l,
        oy + 81.5,
        w,
        "Colour: twelve hues, the primaries, then skin, sky and foliage.",
    );
    let mut colours: Vec<[f64; 3]> = (0..12)
        .map(|i| hsv(f64::from(i) * 30.0, 0.65, 0.85))
        .collect();
    colours.extend([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
    colours.extend([[0.0, 1.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 0.0]]);
    colours.extend([[0.45, 0.32, 0.26], [0.76, 0.59, 0.51], [0.36, 0.48, 0.61]]);
    colours.extend([[0.34, 0.42, 0.26], [0.51, 0.5, 0.69], [0.39, 0.74, 0.67]]);
    let cell = w / 12.0;
    for (i, c) in colours.into_iter().enumerate() {
        let (col, row) = ((i % 12) as f64, (i / 12) as f64);
        s.rect(l + col * cell, oy + 86.0 + row * 15.0, cell, 15.0, &hex(c));
    }

    let mut y = oy + 121.0;
    s.note(
        l,
        y - 3.5,
        140.0,
        "Text: every size sharp and readable, 6 pt included.",
    );
    for pt in [6.0, 8.0, 10.0, 12.0, 14.0] {
        let line = if pt < 12.0 {
            format!("{pt} pt  Anu & Rahul, 24 December 2026, 0123456789")
        } else {
            format!("{pt} pt  Anu & Rahul, 0123456789")
        };
        s.text(l, y, 140.0, &line, "Poppins", pt, INK);
        y += pt * 0.3528 * 1.45 + 0.8;
    }
    for (font, sample) in [
        ("Lora", "Lora 11 pt: Together is a wonderful place to be"),
        (
            "Playfair Display",
            "Playfair Display 11 pt: The wedding of Anu & Rahul",
        ),
        ("Noto Sans Malayalam", "വിവാഹം  Noto Sans Malayalam 11 pt"),
        ("Noto Sans Devanagari", "विवाह  Noto Sans Devanagari 11 pt"),
        ("Noto Sans Tamil", "திருமணம்  Noto Sans Tamil 11 pt"),
    ] {
        s.text(l, y, 140.0, sample, font, 11.0, INK);
        y += 5.6;
    }
    s.rect(l, oy + 181.0, 140.0, 12.0, INK);
    s.text(
        l + 3.0,
        oy + 182.0,
        134.0,
        "6 pt white on black: Anu & Rahul, 0123456789",
        "Poppins",
        6.0,
        "#FFFFFF",
    );
    s.text(
        l + 3.0,
        oy + 186.0,
        134.0,
        "9 pt white on black: Anu & Rahul",
        "Poppins",
        9.0,
        "#FFFFFF",
    );

    let fx = l + 146.0;
    s.note(fx, oy + 117.5, 60.0, "Lines 0.05 to 0.5 mm: all visible.");
    let widths = [0.05, 0.1, 0.15, 0.2, 0.3, 0.5];
    s.rect(fx, oy + 155.0, 60.0, 30.0, INK);
    for (k, &lw) in widths.iter().enumerate() {
        let x = fx + 3.0 + k as f64 * 9.5;
        s.rect(x, oy + 121.0, lw, 26.0, INK);
        s.rect(x, oy + 158.0, lw, 24.0, "#FFFFFF");
        s.note(x - 1.5, oy + 148.0, 9.0, &format!("{lw}"));
    }

    let px = fx + 66.0;
    let pw = ox + CARD.0 - 12.0 - px;
    s.note(px, oy + 117.5, pw, "Smooth: no bands in the ramps.");
    s.photo(
        Rect {
            x: px,
            y: oy + 121.0,
            w: pw,
            h: 30.0,
        },
        GRADIENT,
    );
    s.note(
        px,
        oy + 153.5,
        pw,
        "Sharp: spokes clear close to the centre.",
    );
    s.photo(
        Rect {
            x: px + (pw - 34.0) / 2.0,
            y: oy + 158.0,
            w: 34.0,
            h: 34.0,
        },
        STAR,
    );
}

/// The sheet: the card on the left page; on the right, the gradient into the bleed, a large star
/// and what the marks mean. Gold fills the bleed; a thin line runs 2 mm inside the trim.
pub fn sheet_spreads(album: &Album) -> Vec<Element> {
    let p = &album.preset;
    let (pw, ph, b) = (p.page.w, p.page.h, p.bleed_mm);
    let full = pw * f64::from(p.pages_per_spread);
    let mut s = Sheet {
        elements: Vec::new(),
        next: 0,
    };
    if b > 0.0 {
        for r in [
            Rect {
                x: -b,
                y: -b,
                w: full + 2.0 * b,
                h: b,
            },
            Rect {
                x: -b,
                y: ph,
                w: full + 2.0 * b,
                h: b,
            },
            Rect {
                x: -b,
                y: 0.0,
                w: b,
                h: ph,
            },
            Rect {
                x: full,
                y: 0.0,
                w: b,
                h: ph,
            },
        ] {
            s.rect(r.x, r.y, r.w, r.h, "#F8B929");
        }
    }
    let trim_line = Rect {
        x: 2.0,
        y: 2.0,
        w: full - 4.0,
        h: ph - 4.0,
    };
    let what = format!(
        "{} · JPEG 95 · sRGB · {} DPI. Print at 100 % with colour correction off.",
        album.name, p.dpi
    );
    if p.pages_per_spread == 1 {
        card(&mut s, 0.0, 0.0, &what);
        s.outline(trim_line, 0.25, INK);
        return s.elements;
    }
    let safe = p.safe_mm;
    for page in 0..2 {
        let x = f64::from(page) * pw;
        s.outline(
            Rect {
                x: x + safe,
                y: safe,
                w: pw - 2.0 * safe,
                h: ph - 2.0 * safe,
            },
            0.2,
            "#9E9BA3",
        );
    }
    s.rect(pw - p.gutter_mm, 0.0, 2.0 * p.gutter_mm, ph, "#EFE9E1");
    card(&mut s, (pw - CARD.0) / 2.0, (ph - CARD.1) / 2.0, &what);
    s.photo(
        Rect {
            x: pw + p.gutter_mm,
            y: -b,
            w: pw - p.gutter_mm + b,
            h: 70.0 + b,
        },
        GRADIENT,
    );
    s.photo(
        Rect {
            x: pw + 40.0,
            y: 105.0,
            w: 160.0,
            h: 160.0,
        },
        STAR,
    );
    let mut y = 110.0;
    for line in [
        "How to read this sheet",
        "Gold is bleed: the lab cuts it off. A sliver of gold means a cut outside the trim.",
        "The thin dark line runs 2 mm inside the trim: all four sides should still show it.",
        "The grey frame on each page is the safe area: keep text and faces inside it.",
        "The light band in the middle is the gutter, either side of the fold.",
        "The ramp at the top runs into the bleed and should stay smooth, with no bands.",
    ] {
        let (pt, color) = if y < 111.0 { (14.0, INK) } else { (9.0, NOTE) };
        s.text(pw + 215.0, y, pw - 255.0, line, "Poppins", pt, color);
        y += if pt > 10.0 { 10.0 } else { 9.0 };
    }
    s.outline(trim_line, 0.25, INK);
    s.elements
}
