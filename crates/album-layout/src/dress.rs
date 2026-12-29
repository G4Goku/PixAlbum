//! A ranked layout as elements: its photo frames and, with an album design's look, the page
//! colour and the blocks, lines and sample words among them, in real colours and millimetres.

use std::sync::Arc;

use album_doc::{
    Adjust, Background, Crop, Element, Fade, FrameMask, PhotoFrame, Preset, Rect, Shape, ShapeKind,
    Stroke, TextBox,
};

use crate::color::{Rgb, contrast, mix, rgb};
use crate::geometry::cut_to_bleed;
use crate::look::{Decor, Face, Item, Palette, SlotLook, base_color};
use crate::score::Ranked;
use crate::spread::Group;
use crate::style::Tokens;
use crate::template::Parts;

const PT_PER_MM: f64 = 72.0 / 25.4;
/// Words read at this contrast or better; below it they turn ink or white.
const READABLE: f64 = 3.0;
/// For words on a pale ground in a style whose own ink is pale.
const DARK_INK: &str = "#151417";
const SCRIPT: &str = "Great Vibes";
/// Average letter widths, in ems, for making long words fit their place.
const EM_PER_CHAR: f64 = 0.5;

/// A photo very small, for its colours and for what lies under words.
#[derive(Debug, Clone, PartialEq)]
pub struct Thumb {
    pub width: usize,
    /// Rows of sRGB pixels, `width` each.
    pub pixels: Vec<[u8; 3]>,
}

impl Thumb {
    /// The colour at `u`, `v` (0–1 across and down); None outside the photo.
    fn at(&self, u: f64, v: f64) -> Option<Rgb> {
        let height = self.pixels.len().checked_div(self.width)?;
        if !(0.0..1.0).contains(&u) || !(0.0..1.0).contains(&v) {
            return None;
        }
        let (x, y) = (
            (u * self.width as f64) as usize,
            (v * height as f64) as usize,
        );
        self.pixels
            .get(y * self.width + x)
            .map(|p| p.map(|c| f64::from(c) / 255.0))
    }
}

/// What a design is dressed with.
#[derive(Debug, Clone, PartialEq)]
pub struct Look {
    pub palette: Palette,
    /// The photos of the spread's `Group`, in its order; None for one not read.
    pub thumbs: Vec<Option<Arc<Thumb>>>,
}

/// The print size and style a layout is made for, and the design's look (None: photo places
/// only, in the style's look).
pub struct Setting<'a> {
    pub preset: &'a Preset,
    pub tokens: &'a Tokens,
    pub look: Option<&'a Look>,
}

/// A layout's elements, all with id 0.
#[derive(Debug, Clone, PartialEq)]
pub struct Dressed {
    /// The colour a design gives the page.
    pub page: Option<Background>,
    /// One per slot, in the layout's order.
    pub frames: Vec<PhotoFrame>,
    /// Slots the design shows in black and white, or gives an edge or round corners.
    pub mono: Vec<usize>,
    pub edged: Vec<usize>,
    /// Blocks, lines and words, each with how many frames lie under it.
    pub decor: Vec<(usize, Element)>,
}

/// `ranked` made into elements; `page` is the page as it is without a design. Photos follow the
/// ranking's assignment (an index into `group.photos`; past its end, an empty frame).
pub fn dress(ranked: &Ranked, group: &Group, page: &Background, with: &Setting) -> Dressed {
    let free = match &ranked.layout.parts {
        Parts::Free(slots) => slots.as_slice(),
        _ => &[],
    };
    let height = with.preset.spread().h;
    let mut out = Dressed {
        page: None,
        frames: Vec::with_capacity(ranked.slots.len()),
        mono: Vec::new(),
        edged: Vec::new(),
        decor: Vec::new(),
    };
    for (k, slot) in ranked.slots.iter().enumerate() {
        let p = ranked.photos.get(k).copied().unwrap_or(usize::MAX);
        let mut f = PhotoFrame::new(0, slot.rect);
        f.photo = group.photos.get(p).cloned().flatten();
        f.crop = if f.photo.is_some() {
            ranked.crops[k].crop
        } else {
            Crop::default()
        };
        f.adjust = group.adjust.get(p).cloned().flatten();
        if with.look.is_none() {
            f.border = with.tokens.border.clone();
            f.radius_mm = with.tokens.radius_mm;
            f.shadow = with.tokens.shadow.clone();
        } else if let Some(look) = free.get(k).and_then(|s| s.look) {
            wear(&mut f, &look, height);
            if look.mono && !group.adjust.get(p).is_some_and(|a| is_mono(a.as_ref())) {
                out.mono.push(k);
            }
            if look.edge.is_some() || look.radius.is_some() || look.corners.is_some() {
                out.edged.push(k);
            }
        }
        out.frames.push(f);
    }
    let Some(look) = with.look else { return out };
    let mut palette = look.palette.clone();
    palette.paper = base_color(page).to_owned();
    out.page = ranked.layout.page.map(|tone| Background::Color {
        color: palette.color(tone).to_owned(),
    });
    for d in &ranked.layout.decor {
        let rect = cut_to_bleed(d.at, with.preset);
        let element = match &d.item {
            Item::Block {
                tone,
                opacity,
                radius,
                corners,
                fade,
            } => {
                let mut s = Shape::new(0, rect, ShapeKind::Rectangle);
                s.fill = Some(palette.color(*tone).to_owned());
                s.opacity = *opacity;
                s.radius_mm = mm(radius * height);
                s.corners_mm = corners.map(|c| c.map(|r| mm(r * height)));
                s.fade = *fade;
                Element::Shape(s)
            }
            Item::Outline {
                tone,
                weight,
                radius,
            } => {
                let mut s = Shape::new(0, rect, ShapeKind::Rectangle);
                s.stroke = Some(Stroke {
                    width_mm: mm(weight * height).max(0.05),
                    color: palette.color(*tone).to_owned(),
                });
                s.radius_mm = mm(radius * height);
                Element::Shape(s)
            }
            Item::Words { .. } => {
                let mut t = words(d, height, with);
                let wanted = palette.color(tone_of(&d.item)).to_owned();
                let under = Under {
                    page: rgb(base_color(out.page.as_ref().unwrap_or(page))),
                    out: &out,
                    ranked,
                    thumbs: &look.thumbs,
                };
                t.color = readable(&wanted, under.behind(d.over, area(&t)), &palette.ink);
                Element::Text(t)
            }
        };
        out.decor.push((d.over, element));
    }
    out
}

fn mm(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn is_mono(a: Option<&Adjust>) -> bool {
    a.is_some_and(|a| a.mono)
}

fn wear(f: &mut PhotoFrame, look: &SlotLook, height: f64) {
    f.opacity = look.opacity.unwrap_or(1.0);
    if look.mono {
        f.adjust.get_or_insert_with(Adjust::default).mono = true;
    }
    f.border = look.edge.map(|e| Stroke {
        width_mm: mm(e * height),
        color: "#FFFFFF".into(),
    });
    f.radius_mm = mm(look.radius.unwrap_or(0.0) * height);
    f.corners_mm = look.corners.map(|c| c.map(|r| mm(r * height)));
    let mask = FrameMask {
        shape: look.shape,
        fade: look.fade,
        brush: None,
    };
    f.mask = (!mask.is_plain()).then_some(mask);
}

fn tone_of(item: &Item) -> crate::look::Tone {
    match item {
        Item::Block { tone, .. } | Item::Outline { tone, .. } | Item::Words { tone, .. } => *tone,
    }
}

/// The text box for a place for words: one line high, in the middle of the place, smaller when
/// the words would not fit. On its side, it turns about its centre.
fn words(d: &Decor, height: f64, with: &Setting) -> TextBox {
    let Item::Words {
        sample,
        face,
        size,
        align,
        turn,
        ..
    } = &d.item
    else {
        unreachable!("called for words only")
    };
    let place = cut_to_bleed(d.at, with.preset);
    let along = if *turn == 0.0 { place.w } else { place.h };
    let chars = sample.chars().count().max(1) as f64;
    let size_mm = (size * height).min(along / (EM_PER_CHAR * chars));
    let line = size_mm * 1.2;
    let (cx, cy) = (place.x + place.w / 2.0, place.y + place.h / 2.0);
    let rect = Rect {
        x: cx - along / 2.0,
        y: cy - line / 2.0,
        w: along,
        h: line,
    };
    let font = match face {
        Face::Title => with.tokens.title_font.as_str(),
        Face::Body => with.tokens.body_font.as_str(),
        Face::Script => SCRIPT,
    };
    let size_pt = ((size_mm * PT_PER_MM * 10.0).round() / 10.0).clamp(1.0, 500.0);
    let mut t = TextBox::new(0, rect, sample, font, size_pt);
    t.align = (*align).into();
    t.rotation = *turn;
    t.sample = true;
    t
}

/// The page area a text box covers.
pub(crate) fn area(t: &TextBox) -> Rect {
    let r = t.rect;
    if t.rotation.abs() != 90.0 {
        return r;
    }
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    Rect {
        x: cx - r.h / 2.0,
        y: cy - r.w / 2.0,
        w: r.h,
        h: r.w,
    }
}

/// `wanted` when it reads on `behind`, else ink, white or near black. Unknown ground keeps it.
fn readable(wanted: &str, behind: Option<Rgb>, ink: &str) -> String {
    let Some(behind) = behind else {
        return wanted.to_owned();
    };
    let of = |c: &str| contrast(rgb(c), behind);
    if of(wanted) >= READABLE {
        wanted
    } else if of(ink) >= of("#FFFFFF") && of(ink) >= READABLE {
        ink
    } else if of("#FFFFFF") >= of(DARK_INK) {
        "#FFFFFF"
    } else {
        DARK_INK
    }
    .to_owned()
}

/// What has been placed so far, for the colour under an area.
struct Under<'a> {
    page: Rgb,
    out: &'a Dressed,
    ranked: &'a Ranked<'a>,
    thumbs: &'a [Option<Arc<Thumb>>],
}

impl Under<'_> {
    /// The average colour under `area` with `over` frames below it; None when a photo there is
    /// missing or not read.
    fn behind(&self, over: usize, area: Rect) -> Option<Rgb> {
        const ACROSS: usize = 7;
        const DOWN: usize = 3;
        let mut sum = [0.0; 3];
        for i in 0..ACROSS * DOWN {
            let share = |i: usize, n: usize| (i as f64 + 0.5) / n as f64;
            let c = self.point(
                over,
                area.x + area.w * share(i % ACROSS, ACROSS),
                area.y + area.h * share(i / ACROSS, DOWN),
            )?;
            for (s, v) in sum.iter_mut().zip(c) {
                *s += v;
            }
        }
        Some(sum.map(|s| s / (ACROSS * DOWN) as f64))
    }

    fn point(&self, over: usize, x: f64, y: f64) -> Option<Rgb> {
        let inside = |r: Rect| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;
        let mut color = self.page;
        for k in 0..=over {
            for (_, e) in self.out.decor.iter().filter(|(o, _)| *o == k) {
                if let Element::Shape(s) = e
                    && let Some(fill) = &s.fill
                    && inside(s.rect)
                {
                    let (fx, fy) = ((x - s.rect.x) / s.rect.w, (y - s.rect.y) / s.rect.h);
                    color = mix(color, rgb(fill), s.opacity * shown(s.fade, fx, fy));
                }
            }
            let Some(f) = self.out.frames.get(k).filter(|_| k < over) else {
                continue;
            };
            if !inside(f.rect) {
                continue;
            }
            let photo = self.ranked.photos.get(k).copied().unwrap_or(usize::MAX);
            let thumb = self.thumbs.get(photo).and_then(Option::as_ref)?;
            let [ix, iy, iw, ih] = self.ranked.images[k];
            let (fx, fy) = ((x - f.rect.x) / f.rect.w, (y - f.rect.y) / f.rect.h);
            let Some(mut c) = thumb.at((fx - ix) / iw, (fy - iy) / ih) else {
                continue;
            };
            if is_mono(f.adjust.as_ref()) {
                c = [0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]; 3];
            }
            color = mix(
                color,
                c,
                f.opacity * shown(f.mask.and_then(|m| m.fade), fx, fy),
            );
        }
        Some(color)
    }
}

/// How much of a photo or block with this fade shows at a point of it (0–1 across and down).
fn shown(fade: Option<Fade>, x: f64, y: f64) -> f64 {
    use album_doc::FadeEdge::*;
    let Some(fade) = fade else {
        return 1.0;
    };
    let from_edge = match fade.edge {
        Left => x,
        Right => 1.0 - x,
        Top => y,
        Bottom => 1.0 - y,
        Edges => x.min(1.0 - x).min(y).min(1.0 - y) * 2.0,
        Sides => x.min(1.0 - x) * 2.0,
        Ends => y.min(1.0 - y) * 2.0,
    };
    (from_edge / fade.size).clamp(0.0, 1.0)
}

#[cfg(test)]
#[path = "dress_tests.rs"]
mod tests;
