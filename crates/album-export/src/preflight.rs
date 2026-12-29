//! Preflight: what would print wrong, checked before an export. Pure: the album plus what the
//! catalog knows about each photo. Errors stop an export; warnings are for the designer to
//! judge. Faces in the gutter come with face detection (Step 8).

use std::collections::HashMap;
use std::fmt::Write as _;

use album_doc::{Album, Background, CustomFonts, Element, Looks, Rect};
use serde::Serialize;
use specta::Type;

use crate::layer::effective_ppi;
use crate::tone::ToneShift;

/// What the catalog knows about a photo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhotoFacts {
    /// Upright size in pixels (orientation applied).
    pub width: u32,
    pub height: u32,
    /// The original is not where the catalog last saw it.
    pub missing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Level {
    Error,
    Warning,
}

#[derive(Debug, Clone, PartialEq, Serialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Problem {
    /// The original is missing, or no longer in the library.
    Missing,
    /// Fewer photo pixels per printed inch than the export asks for.
    LowResolution { ppi: f64, dpi: u32 },
    /// A frame with no photo.
    EmptyFrame,
    /// Text reaches past the safe area, toward the trim.
    OutsideSafeArea,
    /// Text sits in the gutter, where the fold swallows it.
    InGutter,
    /// The photo is used more than once; `first` is the spread index of its first use.
    Repeated { uses: u32, first: u32 },
    /// The photo's look is neither built in nor in the project (or cannot be read): it prints
    /// without it.
    MissingLook { id: String },
    /// The text's font is neither bundled nor among the user's own: it prints in the default one.
    MissingFont { family: String },
    /// The photo, as it prints, is clearly warmer, cooler, brighter or darker than the others on
    /// the spread: `by` is how far (b* or L*) from their median.
    Tone { shift: ToneShift, by: f64 },
    /// Text on the spine runs over its edges, onto the joints.
    SpineText,
    /// A photo frame lies mostly on the cover's wrap, which folds round the board.
    OnWrap,
    /// The album has fewer or more spreads than the print allows.
    SpreadCount {
        count: u32,
        min: Option<u32>,
        max: Option<u32>,
    },
}

/// One thing preflight found. `spread` is an index (None for the whole album or the cover),
/// `element` an element id (None for the spread's background).
#[derive(Debug, Clone, PartialEq, Serialize, Type)]
pub struct Issue {
    pub level: Level,
    pub spread: Option<u32>,
    /// On the cover.
    pub cover: bool,
    pub element: Option<u32>,
    pub photo: Option<u32>,
    pub problem: Problem,
}

impl Issue {
    /// One line for reports and Claude: where, then what.
    pub fn message(&self) -> String {
        let mut out = String::new();
        let place = match (self.cover, self.spread) {
            (true, _) => Some("Cover".to_owned()),
            (false, Some(s)) => Some(format!("Spread {}", s + 1)),
            (false, None) => None,
        };
        if let Some(place) = place {
            out.push_str(&place);
            out.push_str(if self.element.is_none() && self.photo.is_some() {
                ", background: "
            } else {
                ": "
            });
        }
        let photo = self.photo.map(|p| format!("photo {p}")).unwrap_or_default();
        let _ = match &self.problem {
            Problem::Missing => write!(out, "{photo} is missing; relink it in the Library"),
            Problem::LowResolution { ppi, dpi } => {
                write!(
                    out,
                    "{photo} prints at {} PPI, below the {dpi} DPI asked for",
                    ppi.round()
                )
            }
            Problem::EmptyFrame => write!(out, "empty frame"),
            Problem::MissingLook { id } => write!(
                out,
                "{photo}'s look \"{id}\" is not in this project; it prints without it"
            ),
            Problem::MissingFont { family } => write!(
                out,
                "the font \"{family}\" is not installed; the text prints in {}",
                album_doc::fonts().default
            ),
            Problem::Tone { shift, .. } => write!(
                out,
                "{photo} is much {} than the other photos on the spread",
                shift.word()
            ),
            Problem::OutsideSafeArea => write!(out, "text reaches past the safe area"),
            Problem::InGutter => write!(out, "text is in the gutter"),
            Problem::SpineText => write!(out, "text on the spine runs over its edges"),
            Problem::OnWrap => write!(
                out,
                "the frame lies mostly on the wrap, which folds round the board"
            ),
            Problem::Repeated { uses, first } => {
                write!(
                    out,
                    "{photo} is used {uses} times (first on spread {})",
                    first + 1
                )
            }
            Problem::SpreadCount { count, min, max } => {
                let range = match (min, max) {
                    (Some(lo), Some(hi)) => format!("{lo} to {hi}"),
                    (Some(lo), None) => format!("at least {lo}"),
                    (None, Some(hi)) => format!("at most {hi}"),
                    (None, None) => "any number of".into(),
                };
                write!(
                    out,
                    "The album has {count} spreads; the print takes {range}"
                )
            }
        };
        out
    }
}

impl Problem {
    /// A few words for Claude's table, where the spread and photo have their own columns.
    pub fn brief(&self) -> String {
        match self {
            Problem::Missing => "missing".into(),
            Problem::LowResolution { ppi, dpi } => format!("{} ppi < {dpi} dpi", ppi.round()),
            Problem::EmptyFrame => "empty frame".into(),
            Problem::MissingLook { id } => format!("look {id} missing"),
            Problem::MissingFont { family } => format!("font {family} missing"),
            Problem::Tone { shift, .. } => format!("{} than the spread", shift.word()),
            Problem::OutsideSafeArea => "text past safe area".into(),
            Problem::InGutter => "text in gutter".into(),
            Problem::SpineText => "spine text too wide".into(),
            Problem::OnWrap => "frame on the wrap".into(),
            Problem::Repeated { uses, first } => {
                format!("used {uses} times, first s{:02}", first + 1)
            }
            Problem::SpreadCount { count, min, max } => {
                let range = match (min, max) {
                    (Some(lo), Some(hi)) => format!("{lo}-{hi}"),
                    (Some(lo), None) => format!("at least {lo}"),
                    (None, Some(hi)) => format!("at most {hi}"),
                    (None, None) => "any number".into(),
                };
                format!("{count} spreads, print takes {range}")
            }
        }
    }
}

/// Keeps the album-wide issues and those of the spreads exported (`spreads` holds spread ids;
/// empty means all of them).
pub fn selected(issues: Vec<Issue>, album: &Album, spreads: &[u32]) -> Vec<Issue> {
    if spreads.is_empty() {
        return issues;
    }
    issues
        .into_iter()
        .filter(|i| {
            i.spread.is_none_or(|s| {
                album
                    .spreads
                    .get(s as usize)
                    .is_some_and(|sp| spreads.contains(&sp.id))
            })
        })
        .collect()
}

/// Lengths closer than this count as touching (mm).
const EPS: f64 = 1e-6;

/// Checks the album for an export at `dpi`. Issues come in album order: album-wide first, then
/// each spread's background and elements, front to back as they are stored.
pub fn preflight(
    album: &Album,
    dpi: u32,
    facts: &HashMap<u32, PhotoFacts>,
    looks: &Looks,
    fonts: &CustomFonts,
) -> Vec<Issue> {
    let mut issues = Vec::new();
    let preset = &album.preset;
    let count = album.spreads.len() as u32;
    let (min, max) = (preset.min_spreads, preset.max_spreads);
    if min.is_some_and(|lo| count < lo) || max.is_some_and(|hi| count > hi) {
        issues.push(Issue {
            level: Level::Warning,
            spread: None,
            cover: false,
            element: None,
            photo: None,
            problem: Problem::SpreadCount { count, min, max },
        });
    }
    let trim = preset.spread();
    let bleed_box = Rect {
        x: -preset.bleed_mm,
        y: -preset.bleed_mm,
        w: trim.w + 2.0 * preset.bleed_mm,
        h: trim.h + 2.0 * preset.bleed_mm,
    };
    let safe = preset.safe_mm;
    let gutter = preset
        .fold_x()
        .filter(|_| preset.gutter_mm > 0.0)
        .map(|f| (f - preset.gutter_mm, f + preset.gutter_mm));
    let mut first_use: HashMap<u32, u32> = HashMap::new();
    let uses = print_uses(album);

    for (index, spread) in album.spreads.iter().enumerate() {
        let si = index as u32;
        let issue = |level, element, photo, problem| Issue {
            level,
            spread: Some(si),
            cover: false,
            element,
            photo,
            problem,
        };
        let mut photo_checks =
            |element: Option<u32>, photo: u32, area: Rect, crop, issues: &mut Vec<Issue>| {
                match facts.get(&photo).filter(|f| !f.missing) {
                    None => {
                        issues.push(issue(Level::Error, element, Some(photo), Problem::Missing))
                    }
                    Some(f) => {
                        let ppi = effective_ppi(area, crop, (f.width, f.height));
                        let need = f64::from(dpi);
                        if ppi < need * 2.0 / 3.0 - EPS {
                            let level = if ppi < need / 2.0 - EPS {
                                Level::Error
                            } else {
                                Level::Warning
                            };
                            issues.push(issue(
                                level,
                                element,
                                Some(photo),
                                Problem::LowResolution { ppi, dpi },
                            ));
                        }
                    }
                }
                let n = uses.get(&photo).copied().unwrap_or(0);
                match first_use.get(&photo) {
                    Some(&first) => issues.push(issue(
                        Level::Warning,
                        element,
                        Some(photo),
                        Problem::Repeated { uses: n, first },
                    )),
                    None => {
                        first_use.insert(photo, si);
                    }
                }
            };
        if let Background::Image { photo, crop, .. } = &spread.background {
            photo_checks(None, photo.id, bleed_box, *crop, &mut issues);
        }
        // Once a spread for each font, on the first text box in it.
        let mut missing_fonts: Vec<&str> = Vec::new();
        for e in &spread.elements {
            match e {
                Element::Photo(f) if !f.hidden => match &f.photo {
                    Some(p) => {
                        photo_checks(Some(f.id), p.id, f.rect, f.crop, &mut issues);
                        let look = f.adjust.as_ref().and_then(|a| a.active_look());
                        if let Some(id) = look.filter(|id| looks.get(id).is_none()) {
                            let problem = Problem::MissingLook { id: id.to_owned() };
                            issues.push(issue(Level::Warning, Some(f.id), Some(p.id), problem));
                        }
                    }
                    None => {
                        issues.push(issue(Level::Warning, Some(f.id), None, Problem::EmptyFrame))
                    }
                },
                Element::Text(t) if t.prints() => {
                    if !fonts.has(&t.font) && !missing_fonts.contains(&t.font.as_str()) {
                        missing_fonts.push(&t.font);
                        let family = t.font.clone();
                        let problem = Problem::MissingFont { family };
                        issues.push(issue(Level::Warning, Some(t.id), None, problem));
                    }
                    let b = bounds(t.rect, t.rotation);
                    let inside = b.x >= safe - EPS
                        && b.y >= safe - EPS
                        && b.x + b.w <= trim.w - safe + EPS
                        && b.y + b.h <= trim.h - safe + EPS;
                    if !inside {
                        issues.push(issue(
                            Level::Warning,
                            Some(t.id),
                            None,
                            Problem::OutsideSafeArea,
                        ));
                    }
                    if let Some((left, right)) = gutter
                        && b.x < right - EPS
                        && b.x + b.w > left + EPS
                    {
                        issues.push(issue(Level::Warning, Some(t.id), None, Problem::InGutter));
                    }
                }
                _ => {}
            }
        }
    }
    issues
}

/// How many times each photo prints: visible frames and photo backgrounds.
fn print_uses(album: &Album) -> HashMap<u32, u32> {
    let mut uses = HashMap::new();
    for spread in &album.spreads {
        if let Background::Image { photo, .. } = &spread.background {
            *uses.entry(photo.id).or_insert(0) += 1;
        }
        for e in &spread.elements {
            if let Element::Photo(f) = e
                && let (Some(p), false) = (&f.photo, f.hidden)
            {
                *uses.entry(p.id).or_insert(0) += 1;
            }
        }
    }
    uses
}

/// The box around `rect` turned `rotation` degrees about its centre.
pub(crate) fn bounds(rect: Rect, rotation: f64) -> Rect {
    let (sin, cos) = rotation.to_radians().sin_cos();
    let (w, h) = (
        rect.w * cos.abs() + rect.h * sin.abs(),
        rect.w * sin.abs() + rect.h * cos.abs(),
    );
    let (cx, cy) = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    Rect {
        x: cx - w / 2.0,
        y: cy - h / 2.0,
        w,
        h,
    }
}

#[cfg(test)]
#[path = "preflight_tests.rs"]
mod tests;
