//! Which photos Auto Build would rather keep: the owner's picks and stars first, then the photo
//! checks' keep score; and bursts thinned to the shots worth keeping.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};

use crate::report::{BuildPhoto, LeftOut, LeftOutWhy};
use crate::score::PhotoInfo;

/// The keep score assumed for a photo not checked yet: mid-way, so it neither leads nor trails.
pub const NEUTRAL_KEEP: u8 = 50;

/// How much a photo is worth keeping, to sort by (greater is better): picked, then stars, then
/// the keep score.
pub fn worth(p: &PhotoInfo) -> (bool, u8, u8) {
    (p.pick, p.rating, p.keep.unwrap_or(NEUTRAL_KEEP))
}

fn pixels(p: &PhotoInfo) -> u64 {
    u64::from(p.width) * u64::from(p.height)
}

/// `usable` (indices into `photos`) without each burst's extra shots. A burst keeps its shots
/// that are picked or starred; when none is, its best one: the highest keep score, then the most
/// pixels, then the first. Gives the photos kept, in the order given, and those left out.
pub fn thin_bursts(photos: &[BuildPhoto], usable: &[usize]) -> (Vec<usize>, Vec<LeftOut>) {
    let mut bursts: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for &i in usable {
        if let Some(b) = photos[i].info.burst {
            bursts.entry(b).or_default().push(i);
        }
    }
    let mut gone = HashSet::new();
    for members in bursts.values().filter(|m| m.len() > 1) {
        let chosen: Vec<usize> = members
            .iter()
            .copied()
            .filter(|&i| photos[i].info.pick || photos[i].info.rating > 0)
            .collect();
        let keep = if chosen.is_empty() {
            let best = members.iter().copied().max_by_key(|&i| {
                let p = &photos[i].info;
                (p.keep.unwrap_or(NEUTRAL_KEEP), pixels(p), Reverse(i))
            });
            Vec::from_iter(best)
        } else {
            chosen
        };
        gone.extend(members.iter().copied().filter(|i| !keep.contains(i)));
    }
    let (kept, left): (Vec<usize>, Vec<usize>) = usable.iter().partition(|i| !gone.contains(*i));
    let left_out = left
        .into_iter()
        .map(|i| LeftOut {
            photo: photos[i].photo.id,
            why: LeftOutWhy::Extra,
        })
        .collect();
    (kept, left_out)
}

#[cfg(test)]
#[path = "prefer_tests.rs"]
mod tests;
