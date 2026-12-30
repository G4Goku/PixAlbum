//! Album designs in Auto Build: which of them suit a group of photos, and one of those for its
//! spread, the least used first, so an album does not repeat a design while another suits.

use std::collections::HashMap;

use album_doc::Preset;

use crate::planner::mix;
use crate::score::{PhotoInfo, Ranked, score};
use crate::style::Tokens;
use crate::{Fit, Library};

/// A design scoring less (see `score`) does not suit the group.
const FLOOR: f64 = 60.0;
/// Nor does one that prints a photo below this part of the preset's DPI (plain layouts stop at
/// half), unless the photos are so small that the plain layout is hardly sharper.
const SHARP: f64 = 0.65;
/// ...than this part of the plain layout's resolution.
const HARDLY: f64 = 0.9;
/// Nor one that cuts away more than this part of a photo, such as a strip of eyes: nobody chose
/// that photo for it.
const CUT: f64 = 0.7;
/// Designs within this many points of the best are as good: the seed picks among them.
const CLOSE: f64 = 10.0;
/// Points for a design with more to it than where the photos go.
const LOOK: f64 = 6.0;
/// Points off a group's size once the album has used every design of that size.
const SPENT: f64 = 24.0;
/// Points off for a design made for a spread of another shape, times `stretch`.
const STRETCH: f64 = 20.0;

/// Width over height of the spreads each album's designs come from, by the first letter of the id.
const SHAPES: [(char, f64); 6] = [
    ('a', 24.0 / 16.0),
    ('b', 30.0 / 12.0),
    ('c', 30.0 / 12.0),
    ('d', 30.0 / 12.0),
    ('e', 32.0 / 12.0),
    ('f', 24.0 / 15.0),
];

/// How much an album design is stretched on the preset: 0 on a spread of the shape it was made
/// for.
pub fn stretch(id: &str, preset: &Preset) -> f64 {
    let spread = preset.spread();
    SHAPES
        .iter()
        .find(|(letter, _)| id.starts_with(*letter))
        .map_or(f64::MAX, |(_, shape)| {
            (spread.w / spread.h / shape).ln().abs()
        })
}

/// What a group's design is measured against.
pub(crate) struct Need<'n> {
    pub preset: &'n Preset,
    pub tokens: &'n Tokens,
    /// The lowest resolution a photo may print at.
    ppi: f64,
}

impl<'n> Need<'n> {
    /// `plain`: the plain layout the group would get instead.
    pub fn new(preset: &'n Preset, tokens: &'n Tokens, plain: Option<&Ranked>) -> Self {
        let sharp = SHARP * f64::from(preset.dpi);
        let ppi = plain.map_or(sharp, |r| {
            let lowest = r.crops.iter().map(|c| c.ppi).fold(f64::INFINITY, f64::min);
            sharp.min(HARDLY * lowest)
        });
        Need {
            preset,
            tokens,
            ppi,
        }
    }
}

/// The designs an album may use.
pub(crate) struct Designs<'a> {
    /// By photo count, each with the points it has on this book whatever the photos.
    by_count: Vec<Vec<(Fit<'a>, f64)>>,
}

impl<'a> Designs<'a> {
    /// The library's designs for this preset and style with up to `hold` photos; those with
    /// places for words only when `words`. None on single pages: designs are two-page spreads.
    pub fn new(
        library: &'a Library,
        preset: &Preset,
        style: &str,
        words: bool,
        hold: usize,
    ) -> Self {
        let mut by_count = vec![Vec::new(); hold + 1];
        if preset.fold_x().is_some() {
            for fit in library.fitting(preset, style) {
                let l = fit.layout;
                if l.photos > hold || (l.has_words() && !words) {
                    continue;
                }
                let look = if l.has_look() { LOOK } else { 0.0 };
                let points = look - (STRETCH * stretch(&l.id, preset)).min(STRETCH);
                by_count[l.photos].push((fit, points));
            }
        }
        Designs { by_count }
    }

    /// The designs that suit the group with their points, best first.
    fn suiting(&self, group: &[PhotoInfo], need: &Need) -> Vec<(f64, Ranked<'a>)> {
        let Some(fits) = self.by_count.get(group.len()) else {
            return Vec::new();
        };
        let mut found: Vec<_> = fits
            .iter()
            .filter_map(|(fit, points)| {
                let r = score(fit, group, need.preset, need.tokens, &[])?;
                let whole = r.crops.iter().all(|c| c.ppi >= need.ppi && c.loss <= CUT);
                (whole && r.score >= FLOOR).then_some((r.score + points, r))
            })
            .collect();
        found.sort_by(|(a, x), (b, y)| b.total_cmp(a).then_with(|| x.layout.id.cmp(&y.layout.id)));
        found
    }

    /// The best design's score for the group, less the more of the designs of its size the
    /// album has `used`: runs of other sizes then bring new ones. None when no design suits it.
    pub fn best(
        &self,
        group: &[PhotoInfo],
        used: &HashMap<String, usize>,
        need: &Need,
    ) -> Option<f64> {
        let found = self.suiting(group, need);
        let uses: usize = found
            .iter()
            .filter_map(|(_, r)| used.get(&r.layout.id))
            .sum();
        let spent = uses as f64 / found.len().max(1) as f64;
        found.first().map(|(_, r)| r.score - SPENT * spent)
    }

    /// The design for a group: of those that suit it and were `used` least, the seed's pick
    /// among the ones close to the best. `at` is the spread's place in the album.
    pub fn choose(
        &self,
        group: &[PhotoInfo],
        used: &HashMap<String, usize>,
        need: &Need,
        seed: u64,
        at: usize,
    ) -> Option<Ranked<'a>> {
        let mut found = self.suiting(group, need);
        let uses = |r: &Ranked| used.get(&r.layout.id).copied().unwrap_or(0);
        let least = found.iter().map(|(_, r)| uses(r)).min()?;
        found.retain(|(_, r)| uses(r) == least);
        let best = found[0].0;
        let close = found.partition_point(|(s, _)| *s >= best - CLOSE);
        let k = (mix(seed, at as u64) % close as u64) as usize;
        Some(found.swap_remove(k).1)
    }
}
