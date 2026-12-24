//! Auto Build's first steps, in plain numbers: the order photos are laid out in, chapters at
//! large time gaps, and how many spreads each chapter gets.

use std::cmp::Reverse;
use std::ops::Range;

use crate::style::Density;

/// A chapter break needs a gap at least this long...
pub const MIN_BREAK_MS: i64 = 20 * 60 * 1000;
/// ...and at least this many times the shoot's median gap.
const BREAK_FACTOR: i64 = 12;
/// Chapters with fewer photos join a neighbour.
pub const MIN_CHAPTER: usize = 6;
/// A chapter split to follow a blueprint keeps at least this many photos on each side.
const MIN_SPLIT: usize = 3;

/// A chapter as a blueprint plans it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterPlan {
    pub name: String,
    /// The fewest and most spreads it takes when the pacing decides the length.
    pub spreads: Option<(usize, usize)>,
}

/// Photos to lay out per spread for each pacing (the middle of its range).
pub fn target(density: Density) -> f64 {
    match density {
        Density::Airy => 2.5,
        Density::Balanced => 5.0,
        Density::Dense => 8.5,
    }
}

/// Positions of `times` in the order to lay them out: by time, then those without one in the
/// order given.
pub fn time_order(times: &[Option<i64>]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..times.len()).collect();
    order.sort_by_key(|&i| (times[i].is_none(), times[i], i));
    order
}

/// Chapters as ranges of positions in the laid-out order, with the time gap between each
/// chapter and the next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chapters {
    pub ranges: Vec<Range<usize>>,
    /// `gaps[i]` lies between chapter `i` and `i + 1`.
    pub gaps: Vec<i64>,
}

impl Chapters {
    /// Chapters for photos already in time order (untimed ones last, see `time_order`): breaks
    /// at the large gaps, then small chapters joined to the neighbour across the smaller gap.
    /// Untimed photos belong to the last chapter.
    pub fn split(times: &[Option<i64>]) -> Chapters {
        let mut c = Chapters {
            ranges: std::iter::once(0..times.len()).collect(),
            gaps: Vec::new(),
        };
        let timed: Vec<i64> = times.iter().map_while(|t| *t).collect();
        if timed.len() < 2 {
            return c;
        }
        let steps: Vec<i64> = timed.windows(2).map(|w| w[1] - w[0]).collect();
        let mut sorted = steps.clone();
        sorted.sort_unstable();
        let median = sorted[sorted.len() / 2];
        let limit = MIN_BREAK_MS.max(BREAK_FACTOR.saturating_mul(median));
        c.ranges.clear();
        let mut start = 0;
        for (i, &gap) in steps.iter().enumerate() {
            if gap >= limit {
                c.ranges.push(start..i + 1);
                c.gaps.push(gap);
                start = i + 1;
            }
        }
        c.ranges.push(start..times.len());
        c.join_small();
        c
    }

    /// Like `split`, then fitted to `n` chapters as far as the shoot allows: joined across the
    /// smallest gaps when there are more, split at the largest gaps inside chapters when there
    /// are fewer (each part keeping `MIN_SPLIT` photos).
    pub fn fit(times: &[Option<i64>], n: usize) -> Chapters {
        let mut c = Chapters::split(times);
        c.at_most(n);
        while c.len() < n {
            let best = c
                .ranges
                .iter()
                .enumerate()
                .flat_map(|(at, r)| {
                    let cuts = r.start + MIN_SPLIT..=r.end.saturating_sub(MIN_SPLIT);
                    cuts.filter_map(move |cut| Some((times[cut]? - times[cut - 1]?, at, cut)))
                })
                .max_by_key(|&(gap, _, cut)| (gap, Reverse(cut)));
            let Some((gap, at, cut)) = best else {
                break;
            };
            let end = c.ranges[at].end;
            c.ranges[at].end = cut;
            c.ranges.insert(at + 1, cut..end);
            c.gaps.insert(at, gap);
        }
        c
    }

    pub fn len(&self) -> usize {
        self.ranges.len()
    }

    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    /// Joins chapter `i` and the next one.
    fn join(&mut self, i: usize) {
        let next = self.ranges.remove(i + 1);
        self.ranges[i].end = next.end;
        self.gaps.remove(i);
    }

    /// Joins the smallest chapter under `MIN_CHAPTER` photos to a neighbour, until none is.
    fn join_small(&mut self) {
        while self.len() > 1 {
            let Some(i) = (0..self.len())
                .filter(|&i| self.ranges[i].len() < MIN_CHAPTER)
                .min_by_key(|&i| (self.ranges[i].len(), i))
            else {
                return;
            };
            let before = i.checked_sub(1).map(|j| self.gaps[j]);
            let after = self.gaps.get(i).copied();
            match (before, after) {
                (Some(b), Some(a)) if b <= a => self.join(i - 1),
                (Some(_), None) => self.join(i - 1),
                _ => self.join(i),
            }
        }
    }

    /// Joins the chapters across the smallest gaps until there are at most `most`.
    pub fn at_most(&mut self, most: usize) {
        while self.len() > most.max(1) {
            let i = (0..self.gaps.len())
                .min_by_key(|&i| (self.gaps[i], i))
                .expect("more than one chapter has a gap");
            self.join(i);
        }
    }

    pub fn sizes(&self) -> Vec<usize> {
        self.ranges.iter().map(Range::len).collect()
    }
}

/// Which of `plans` blueprint chapters each of `chapters` takes its name from: one each while
/// they last, else spaced evenly from the first to the last.
pub fn spaced(chapters: usize, plans: usize) -> Vec<usize> {
    if chapters >= plans || chapters <= 1 {
        return (0..chapters)
            .map(|i| i.min(plans.saturating_sub(1)))
            .collect();
    }
    (0..chapters)
        .map(|i| (i * (plans - 1) + (chapters - 1) / 2) / (chapters - 1))
        .collect()
}

/// Spreads per chapter when the album's length is up to the pacing: about `target` photos a
/// spread, and never more than `hold`.
pub fn auto_spreads(sizes: &[usize], density: Density, hold: usize) -> Vec<usize> {
    let t = target(density);
    sizes
        .iter()
        .map(|&n| {
            ((n as f64 / t).round() as usize)
                .max(n.div_ceil(hold.max(1)))
                .max(1)
        })
        .collect()
}

/// Shares `total` spreads among chapters of these sizes: one each, then each further spread to
/// the chapter with the most photos per spread, which keeps the fullest spread as light as it
/// can be. `total` is at least the number of chapters.
pub fn share_spreads(sizes: &[usize], total: usize) -> Vec<usize> {
    let mut k = vec![1usize; sizes.len()];
    for _ in sizes.len()..total {
        let i = (0..sizes.len())
            .max_by(|&a, &b| {
                let (ra, rb) = (sizes[a] * k[b], sizes[b] * k[a]);
                ra.cmp(&rb).then(b.cmp(&a))
            })
            .expect("at least one chapter");
        k[i] += 1;
    }
    k
}

#[cfg(test)]
#[path = "chapters_tests.rs"]
mod tests;
