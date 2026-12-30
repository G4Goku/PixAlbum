//! PixAlbum layouts: templates, their geometry on a print preset, style tokens, smart crops and
//! layout scores. Pure Rust, no I/O; the seed library ships in `assets/templates/layouts.json`.

mod assemble;
mod blueprint;
mod build;
mod chapters;
mod color;
mod cover;
mod crop;
mod designs;
mod dress;
mod free;
mod geometry;
mod look;
mod planner;
mod prefer;
mod reflow;
mod report;
mod score;
mod spread;
mod style;
mod template;
mod title;

use std::collections::HashMap;
use std::sync::LazyLock;

use album_doc::{Binding, Preset};

pub use assemble::{Colors, TITLE};
pub use blueprint::{
    Blueprint, BlueprintChapter, BlueprintTitle, TitleField, blueprint, blueprints, for_event,
};
pub use build::build;
pub use chapters::{
    ChapterPlan, Chapters, MIN_BREAK_MS, MIN_CHAPTER, auto_spreads, share_spreads, spaced,
    time_order,
};
pub use color::{Rgb, contrast, hex, luminance, mix, rgb};
pub use cover::{SPINE_TITLE_MM, new_cover};
pub use crop::{Area, CropChoice, Keep, Region, judge, placement, smart_crop};
pub use designs::stretch;
pub use dress::{Dressed, Look, Setting, Thumb, dress};
pub use free::{Side, free_space};
pub use geometry::{SlotRect, place, place_page, signature, usable};
pub use look::{Align, Decor, Face, Item, Palette, SlotLook, Tone};
pub use prefer::{NEUTRAL_KEEP, thin_bursts, worth};
pub use reflow::{Reflowed, reflow};
pub use report::{
    Build, BuildError, BuildOptions, BuildPhoto, ChapterInfo, LeftOut, LeftOutWhy, LowPpi, Mix,
    SpreadReport,
};
pub use score::{PhotoInfo, Ranked, Reason, Why, assign, rank, score, score_with};
pub use spread::{Arranged, Group, arrange, group, saved_spec};
pub use style::{Density, FALLBACK, Tokens, scale, styles_with_tokens, tokens, tokens_for};
pub use template::{Bleed, FreeSlot, Layout, LayoutSpec, Node, Part, Parts, Role, Scope};
pub use title::{Title, title_elements};

const LAYOUTS_JSON: &str = include_str!("../../../assets/templates/layouts.json");
const DESIGNS_JSON: &str = include_str!("../../../assets/templates/album_designs.json");

/// The most photo slots one layout may have.
pub const MAX_SLOTS: usize = 30;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum LayoutError {
    #[error("Layout notation: {0}")]
    Notation(String),
    #[error("Layout {id}: {why}")]
    Invalid { id: String, why: String },
    #[error("Layout library: {0}")]
    Json(String),
}

fn invalid(id: &str, why: impl Into<String>) -> LayoutError {
    LayoutError::Invalid {
        id: id.to_owned(),
        why: why.into(),
    }
}

/// A set of layouts, with page references resolved.
#[derive(Debug, Clone, PartialEq)]
pub struct Library {
    layouts: Vec<Layout>,
}

/// A layout that suits a spread, with its slots placed.
#[derive(Debug, Clone, PartialEq)]
pub struct Fit<'a> {
    pub layout: &'a Layout,
    pub slots: Vec<SlotRect>,
}

static BUILTIN: LazyLock<Library> = LazyLock::new(|| {
    Library::from_json(LAYOUTS_JSON).expect("assets/templates/layouts.json is valid (tested)")
});

static DESIGNS: LazyLock<Library> = LazyLock::new(|| {
    Library::from_json(DESIGNS_JSON).expect("assets/templates/album_designs.json is valid (tested)")
});

impl Library {
    /// The spreads of finished albums as free-form layouts with their look, to pick by hand
    /// and for Auto Build. Kept apart from `builtin`, so suggestions and re-flow do not use them.
    pub fn album_designs() -> &'static Library {
        &DESIGNS
    }

    /// The seed library that ships with PixAlbum.
    pub fn builtin() -> &'static Library {
        &BUILTIN
    }

    pub fn from_json(text: &str) -> Result<Library, LayoutError> {
        let specs: Vec<LayoutSpec> =
            serde_json::from_str(text).map_err(|e| LayoutError::Json(e.to_string()))?;
        Library::from_specs(&specs)
    }

    /// Checks every entry and resolves `@id` page references (to page layouts anywhere in the
    /// list).
    pub fn from_specs(specs: &[LayoutSpec]) -> Result<Library, LayoutError> {
        let mut pages: HashMap<&str, Node> = HashMap::new();
        for s in specs {
            if s.scope == Scope::Page
                && let Some(text) = &s.layout
            {
                pages.insert(
                    &s.id,
                    Node::parse(text).map_err(|e| invalid(&s.id, e.to_string()))?,
                );
            }
        }
        let mut seen = HashMap::new();
        let mut layouts = Vec::with_capacity(specs.len());
        for s in specs {
            if s.id.is_empty() || s.id.len() > 64 {
                return Err(invalid(&s.id, "an id is 1 to 64 characters"));
            }
            if seen.insert(s.id.as_str(), ()).is_some() {
                return Err(invalid(&s.id, "the id is used twice"));
            }
            layouts.push(resolve(s, &pages)?);
        }
        Ok(Library { layouts })
    }

    /// This library with more layouts (the user's saved ones) after its own; their ids must be
    /// new to it.
    pub fn with(&self, specs: &[LayoutSpec]) -> Result<Library, LayoutError> {
        let extra = Library::from_specs(specs)?;
        let mut layouts = self.layouts.clone();
        for l in extra.layouts {
            if self.get(&l.id).is_some() {
                return Err(invalid(&l.id, "the id is used twice"));
            }
            layouts.push(l);
        }
        Ok(Library { layouts })
    }

    pub fn layouts(&self) -> &[Layout] {
        &self.layouts
    }

    pub fn get(&self, id: &str) -> Option<&Layout> {
        self.layouts.iter().find(|l| l.id == id)
    }

    /// Layouts for a whole spread of this preset in this style, placed. Two-page spreads take
    /// spread layouts (no fold-crossing ones on press books); single pages take page layouts and
    /// fold-free spread-wide ones. The style limits photos a page and, when it never bleeds,
    /// leaves out bleeding layouts; slots too small or too thin for a photo rule a layout out.
    pub fn fitting(&self, preset: &Preset, style: &str) -> Vec<Fit<'_>> {
        let t = tokens_for(style, preset);
        let two_pages = preset.fold_x().is_some();
        self.layouts
            .iter()
            .filter(|l| l.suits(style))
            .filter(|l| !(l.fold && preset.binding == Binding::PressBook))
            .filter(|l| match (&l.parts, two_pages) {
                // Saved layouts are the user's own: offered whatever the style's limits.
                (Parts::Free(_), _) => true,
                (Parts::Pages(p), true) => p
                    .iter()
                    .all(|n| n.as_ref().map_or(0, Node::slots) <= t.max_per_page),
                (Parts::Pages(_), false) => false,
                (_, true) => l.scope == Scope::Spread && l.photos <= 2 * t.max_per_page,
                (_, false) => l.photos <= t.max_per_page,
            })
            .filter_map(|l| {
                let slots = place(l, preset, &t)?;
                if matches!(l.parts, Parts::Free(_)) {
                    return Some(Fit { layout: l, slots });
                }
                let bleeds = slots.iter().any(|s| s.bleeds);
                (usable(&slots) && !(bleeds && t.bleed <= 0.0)).then_some(Fit { layout: l, slots })
            })
            .collect()
    }
}

fn resolve(s: &LayoutSpec, pages: &HashMap<&str, Node>) -> Result<Layout, LayoutError> {
    let given = [s.layout.is_some(), s.pages.is_some(), s.free.is_some()];
    if given.iter().filter(|g| **g).count() != 1 {
        return Err(invalid(&s.id, "give one of layout, pages or free"));
    }
    let parse = |text: &str| Node::parse(text).map_err(|e| invalid(&s.id, e.to_string()));
    let parts = if let Some(text) = &s.layout {
        if s.scope == Scope::Spread && !s.fold {
            return Err(invalid(
                &s.id,
                "a spread-wide layout crosses the fold: set fold",
            ));
        }
        Parts::Whole(parse(text)?)
    } else if let Some([left, right]) = &s.pages {
        if s.scope != Scope::Spread {
            return Err(invalid(&s.id, "pages belong to a spread layout"));
        }
        if s.fold {
            return Err(invalid(&s.id, "two pages never cross the fold"));
        }
        let page = |text: &str| -> Result<Option<Node>, LayoutError> {
            let text = text.trim();
            if text == "_" {
                return Ok(None);
            }
            let (mirror, rest) = match text.strip_prefix('~') {
                Some(rest) => (true, rest),
                None => (false, text),
            };
            let node = match rest.strip_prefix('@') {
                Some(id) => pages
                    .get(id)
                    .cloned()
                    .ok_or_else(|| invalid(&s.id, format!("no page layout {id}")))?,
                None if mirror => return Err(invalid(&s.id, "~ goes before @id")),
                None => parse(rest)?,
            };
            Ok(Some(if mirror { node.mirrored() } else { node }))
        };
        Parts::Pages([page(left)?, page(right)?])
    } else {
        let free = s.free.clone().unwrap_or_default();
        for f in &free {
            let ok = [f.x, f.y, f.w, f.h].iter().all(|v| v.is_finite())
                && f.w > 0.0
                && f.h > 0.0
                && f.x >= -0.2
                && f.y >= -0.2
                && f.x + f.w <= 1.2
                && f.y + f.h <= 1.2;
            if !ok {
                return Err(invalid(&s.id, "a free slot lies outside the page"));
            }
            if let Some(why) = f.look.as_ref().and_then(SlotLook::problem) {
                return Err(invalid(&s.id, why));
            }
        }
        Parts::Free(free)
    };
    if !matches!(parts, Parts::Free(_)) && (s.page.is_some() || !s.decor.is_empty()) {
        return Err(invalid(&s.id, "only a free layout has a look"));
    }
    if s.scope == Scope::Page && s.fold {
        return Err(invalid(&s.id, "a page layout never crosses the fold"));
    }
    let photos = match &parts {
        Parts::Whole(n) => n.slots(),
        Parts::Pages(p) => p.iter().flatten().map(Node::slots).sum(),
        Parts::Free(f) => f.len(),
    };
    if photos == 0 || photos > MAX_SLOTS {
        return Err(invalid(
            &s.id,
            format!("a layout has 1 to {MAX_SLOTS} photos"),
        ));
    }
    if let Some(why) = s.decor.iter().find_map(|d| d.problem(photos)) {
        return Err(invalid(&s.id, why));
    }
    Ok(Layout {
        id: s.id.clone(),
        scope: s.scope,
        parts,
        fold: s.fold,
        photos,
        styles: s.styles.clone(),
        page: s.page,
        decor: s.decor.clone(),
        patterns: s.patterns.clone(),
    })
}

#[cfg(test)]
mod library_tests;
