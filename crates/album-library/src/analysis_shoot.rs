//! The shoot pass: judges every measured photo against the whole shoot, groups bursts of
//! near-duplicates and names the best shot of each. Pure: rows in, changed verdicts out.

use album_catalog::{Measure, ShootRow, Verdict};
use album_imaging::analysis::{Metrics, hash_distance};
use album_imaging::judge::{DUP, NEAR_HASH, Shoot};

/// Near-duplicates are looked for among photos taken at most this long before.
pub const BURST_GAP_MS: i64 = 30_000;
/// Photos without a time are compared with this many photos before them, in import order.
pub const NO_TIME_NEIGHBOURS: usize = 5;

/// The verdicts that differ from the stored ones, by photo id.
pub fn judge_shoot(rows: &[ShootRow]) -> Vec<(i64, Verdict)> {
    let metrics: Vec<Metrics> = rows.iter().map(|r| metrics(&r.measure)).collect();
    let shoot = Shoot::new(&metrics);
    let judged: Vec<_> = metrics.iter().map(|m| shoot.judge(m)).collect();

    let mut groups = Groups::new(rows.len());
    for (i, j) in near_pairs(rows) {
        groups.join(i, j);
    }
    // The best of each group: highest score, then the sharper photo, then the lower id.
    let mut best: Vec<Option<usize>> = vec![None; rows.len()];
    let mut size = vec![0usize; rows.len()];
    for i in 0..rows.len() {
        let root = groups.root(i);
        size[root] += 1;
        let better = match best[root] {
            None => true,
            Some(b) => {
                let key = |k: usize| (judged[k].score, metrics[k].acuity, -rows[k].id);
                let (a, b) = (key(i), key(b));
                a.0 > b.0 || (a.0 == b.0 && (a.1 > b.1 || (a.1 == b.1 && a.2 > b.2)))
            }
        };
        if better {
            best[root] = Some(i);
        }
    }

    let mut changed = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let root = groups.root(i);
        let mut verdict = Verdict {
            score: Some(judged[i].score),
            issues: judged[i].issues,
            group: None,
        };
        if size[root] > 1 {
            let b = best[root].unwrap_or(i);
            verdict.group = Some(rows[b].id);
            if b != i {
                verdict.issues |= DUP;
            }
        }
        if verdict != row.verdict {
            changed.push((row.id, verdict));
        }
    }
    changed
}

pub fn metrics(m: &Measure) -> Metrics {
    Metrics {
        sharp: m.sharp,
        acuity: m.acuity,
        luma: m.luma,
        shadows: m.shadows,
        highlights: m.highlights,
        clip_high: m.clip_high,
        clip_low: m.clip_low,
        noise: m.noise,
        hash: m.hash,
    }
}

pub fn measure(m: &Metrics) -> Measure {
    Measure {
        sharp: m.sharp,
        acuity: m.acuity,
        luma: m.luma,
        shadows: m.shadows,
        highlights: m.highlights,
        clip_high: m.clip_high,
        clip_low: m.clip_low,
        noise: m.noise,
        hash: m.hash,
    }
}

/// Pairs of near-duplicates (indexes into `rows`). Rows come in time order, the ones without a
/// time last: those are compared with their neighbours in that order (by id).
fn near_pairs(rows: &[ShootRow]) -> Vec<(usize, usize)> {
    let near =
        |i: usize, j: usize| hash_distance(rows[i].measure.hash, rows[j].measure.hash) <= NEAR_HASH;
    let mut pairs = Vec::new();
    for (j, row) in rows.iter().enumerate() {
        match row.taken_ms {
            Some(t) => {
                for i in (0..j).rev() {
                    let Some(earlier) = rows[i].taken_ms else {
                        break;
                    };
                    if t - earlier > BURST_GAP_MS {
                        break;
                    }
                    if near(i, j) {
                        pairs.push((i, j));
                    }
                }
            }
            None => {
                for i in (0..j).rev().take(NO_TIME_NEIGHBOURS) {
                    if rows[i].taken_ms.is_some() {
                        break;
                    }
                    if near(i, j) {
                        pairs.push((i, j));
                    }
                }
            }
        }
    }
    pairs
}

/// Union-find over row indexes, so a chain of near-duplicates is one group.
struct Groups(Vec<usize>);

impl Groups {
    fn new(n: usize) -> Self {
        Self((0..n).collect())
    }

    fn root(&mut self, mut i: usize) -> usize {
        while self.0[i] != i {
            self.0[i] = self.0[self.0[i]];
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        if a != b {
            self.0[a.max(b)] = a.min(b);
        }
    }
}

#[cfg(test)]
#[path = "analysis_shoot_tests.rs"]
mod tests;
