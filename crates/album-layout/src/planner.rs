//! What Auto Build asks of the layouts: how many photos a spread can hold, whether a photo can
//! print at all, the hero photo of a chapter, groups that suit the layouts, and the layout for a
//! group (a seeded pick among the best).

use std::collections::HashMap;
use std::ops::Range;

use album_doc::Preset;

use crate::designs::{Designs, Need};
use crate::prefer::worth;
use crate::report::Mix;
use crate::score::{PhotoInfo, Ranked, rank};
use crate::style::Tokens;
use crate::{Fit, Library};

/// A hero photo is at least this much wider than tall.
const HERO_ASPECT: f64 = 1.25;
/// ...and its best one-photo layout scores at least this.
const HERO_SCORE: f64 = 70.0;
/// Candidates tried for a chapter's hero.
const HERO_TRIES: usize = 8;
/// Layouts within this many points of the best are as good: the seed picks among them.
const CLOSE: f64 = 2.0;
/// A group boundary moves only for a gain of at least this.
const GAIN: f64 = 0.5;
const PASSES: usize = 3;
/// A run grows or shrinks by at most this many photos from the even size.
const DRIFT: usize = 2;
/// The value of a group no layout takes.
const NONE: f64 = -1000.0;

pub struct Planner<'a> {
    /// Fits by photo count; index 0 is empty.
    by_count: Vec<Vec<Fit<'a>>>,
    /// Every slot's size in millimetres.
    slots: Vec<(f64, f64)>,
    preset: &'a Preset,
    tokens: &'a Tokens,
    seed: u64,
    /// The most photos one spread takes.
    pub hold: usize,
    /// How much the album uses album designs, and those it may use.
    pub share: Mix,
    designs: Option<Designs<'a>>,
}

impl<'a> Planner<'a> {
    /// None when no layout fits the preset in this style.
    pub fn new(
        fits: &[Fit<'a>],
        preset: &'a Preset,
        tokens: &'a Tokens,
        seed: u64,
    ) -> Option<Self> {
        let hold = fits.iter().map(|f| f.layout.photos).max()?;
        let mut by_count = vec![Vec::new(); hold + 1];
        for f in fits {
            by_count[f.layout.photos].push(f.clone());
        }
        let slots = fits
            .iter()
            .flat_map(|f| f.slots.iter().map(|s| (s.rect.w, s.rect.h)))
            .collect();
        Some(Planner {
            by_count,
            slots,
            preset,
            tokens,
            seed,
            hold,
            share: Mix::Simple,
            designs: None,
        })
    }

    /// Uses album designs too, as much as `share` says; those with places for words when
    /// `words`.
    pub fn with_designs(mut self, share: Mix, words: bool, style: &str) -> Self {
        if share != Mix::Simple {
            let all = Library::album_designs();
            self.designs = Some(Designs::new(all, self.preset, style, words, self.hold));
            self.share = share;
        }
        self
    }

    /// An album design for this group, the ones `used` least first; None when none suits it.
    pub fn choose_design(
        &self,
        group: &[PhotoInfo],
        used: &HashMap<String, usize>,
        at: usize,
    ) -> Option<Ranked<'a>> {
        let designs = self.designs.as_ref()?;
        let plain = self.rank(group, &[]);
        let need = Need::new(self.preset, self.tokens, plain.first());
        designs.choose(group, used, &need, self.seed, at)
    }

    /// How well the layouts the album uses can show the group.
    fn value(&self, group: &[PhotoInfo], used: &HashMap<String, usize>) -> f64 {
        let ranked = self.rank(group, &[]);
        let plain = ranked.first().map_or(NONE, |r| r.score);
        let need = Need::new(self.preset, self.tokens, ranked.first());
        let designs = self.designs.as_ref();
        match designs.and_then(|d| d.best(group, used, &need)) {
            Some(d) if self.share == Mix::Creative => d,
            // Turns: the run may get either.
            Some(d) => (plain + d) / 2.0,
            None => plain,
        }
    }

    /// Whether some slot shows the photo at half the preset's DPI or more.
    pub fn printable(&self, p: &PhotoInfo) -> bool {
        let (iw, ih) = (f64::from(p.width.max(1)), f64::from(p.height.max(1)));
        let floor = f64::from(self.preset.dpi) / 2.0;
        self.slots
            .iter()
            .any(|&(w, h)| 25.4 / (w / iw).max(h / ih) >= floor)
    }

    /// Layouts for this group, best first (see `rank`).
    pub fn rank(&self, group: &[PhotoInfo], recent: &[&str]) -> Vec<Ranked<'a>> {
        match self.by_count.get(group.len()) {
            Some(fits) if !group.is_empty() => rank(fits, group, self.preset, self.tokens, recent),
            _ => Vec::new(),
        }
    }

    /// The layout for a group: the seed's pick among those close to the best, never the
    /// spread before's layout while another is close. `at` is the spread's place in the
    /// album, so each spread draws its own pick.
    pub fn choose(&self, group: &[PhotoInfo], recent: &[&str], at: usize) -> Option<Ranked<'a>> {
        let mut ranked = self.rank(group, recent);
        let best = ranked.first()?.score;
        let before = recent.first().copied();
        let close: Vec<usize> = ranked
            .iter()
            .take_while(|r| r.score >= best - CLOSE)
            .enumerate()
            .filter(|(_, r)| Some(r.layout.id.as_str()) != before)
            .map(|(i, _)| i)
            .collect();
        let k = match close.len() {
            0 => 0,
            n => close[(mix(self.seed, at as u64) % n as u64) as usize],
        };
        Some(ranked.swap_remove(k))
    }

    /// The chapter's hero: among its landscapes, picks first, then stars, then the keep score,
    /// then pixels, the first with a one-photo layout that scores well. An index into `photos`.
    pub fn hero(&self, members: &[usize], photos: &[&PhotoInfo]) -> Option<usize> {
        let mut wide: Vec<usize> = members
            .iter()
            .copied()
            .filter(|&i| {
                let p = photos[i];
                f64::from(p.width) >= HERO_ASPECT * f64::from(p.height)
            })
            .collect();
        wide.sort_by_key(|&i| {
            let p = photos[i];
            let pixels = u64::from(p.width) * u64::from(p.height);
            (std::cmp::Reverse(worth(p)), std::cmp::Reverse(pixels), i)
        });
        wide.into_iter().take(HERO_TRIES).find(|&i| {
            self.rank(std::slice::from_ref(photos[i]), &[])
                .first()
                .is_some_and(|r| r.score >= HERO_SCORE)
        })
    }

    /// `group` (in time order) cut into `count` runs for as many spreads: near-equal at first,
    /// then each boundary moved by one photo while that raises the two runs' best scores, each
    /// run staying within `DRIFT` photos of the even size. `used`: the album designs so far.
    pub fn groups(
        &self,
        group: &[PhotoInfo],
        count: usize,
        used: &HashMap<String, usize>,
    ) -> Vec<Range<usize>> {
        let n = group.len();
        let count = count.min(n);
        if count == 0 {
            return Vec::new();
        }
        let mut sizes: Vec<usize> = (0..count)
            .map(|i| (i + 1) * n / count - i * n / count)
            .collect();
        // Runs stay near the even size, and hold two photos or more when the pace allows.
        let even = n / count;
        let lo = if even >= 2 {
            (even - DRIFT.min(even)).max(2)
        } else {
            1
        };
        let hi = (even + 1 + DRIFT).min(self.hold);
        let mut memo: HashMap<(usize, usize), f64> = HashMap::new();
        let mut value = |start: usize, len: usize| -> f64 {
            if len == 0 || len > self.hold {
                return NONE;
            }
            *memo
                .entry((start, len))
                .or_insert_with(|| self.value(&group[start..start + len], used))
        };
        for _ in 0..PASSES {
            let mut moved = false;
            let mut start = 0;
            for b in 0..count.saturating_sub(1) {
                let (a, c) = (sizes[b], sizes[b + 1]);
                let mut best = (value(start, a) + value(start + a, c), a);
                for na in [a.saturating_sub(1), a + 1] {
                    let Some(nc) = (a + c).checked_sub(na) else {
                        continue;
                    };
                    if na == a || !(lo..=hi).contains(&na) || !(lo..=hi).contains(&nc) {
                        continue;
                    }
                    let v = value(start, na) + value(start + na, nc);
                    if v > best.0 + GAIN {
                        best = (v, na);
                    }
                }
                if best.1 != a {
                    sizes[b + 1] = a + c - best.1;
                    sizes[b] = best.1;
                    moved = true;
                }
                start += sizes[b];
            }
            if !moved {
                break;
            }
        }
        let mut start = 0;
        sizes
            .into_iter()
            .map(|len| {
                start += len;
                start - len..start
            })
            .collect()
    }

    /// A number from the seed and `x`, the same every time.
    pub fn mix(&self, x: u64) -> u64 {
        mix(self.seed, x)
    }
}

/// SplitMix64 of the seed and `x`.
pub(crate) fn mix(seed: u64, x: u64) -> u64 {
    let mut z = seed ^ x.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
