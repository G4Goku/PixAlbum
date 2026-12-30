//! Auto Build: photos (time, size, stars, picks, faces, keep scores, bursts) to a first-draft
//! album. Each burst keeps its best shot (`prefer`). Chapters come from time gaps, spreads per chapter from the pacing or a requested count; a hero spread opens
//! each chapter, the other photos follow in time order in groups that suit the layouts, each
//! with its best layout and smart crops. Pure: the same seed gives the same album.

use album_doc::{Album, MAX_SPREADS};

use crate::Library;
use crate::assemble::{Assembly, Colors};
use crate::chapters::{ChapterPlan, Chapters, auto_spreads, share_spreads, spaced, time_order};
use crate::planner::Planner;
use crate::prefer::thin_bursts;
use crate::report::{
    Build, BuildError, BuildOptions, BuildPhoto, ChapterInfo, LeftOut, LeftOutWhy,
};
use crate::score::PhotoInfo;
use crate::style::tokens_for;

/// Lays `photos` out as `base`'s spreads (its own spreads are replaced). Every photo is placed
/// once or listed in `left_out`. `colors` dresses the album designs; without it they show only
/// where the photos go (enough for a preview: the spreads are the same).
pub fn build(
    base: &Album,
    photos: &[BuildPhoto],
    options: &BuildOptions,
    library: &Library,
    colors: Option<&Colors>,
) -> Result<Build, BuildError> {
    if photos.is_empty() {
        return Err(BuildError::NoPhotos);
    }
    let title = options.title.as_ref().filter(|t| !t.text.trim().is_empty());
    let extra = usize::from(title.is_some());
    if options
        .spreads
        .is_some_and(|s| !(1 + extra..=MAX_SPREADS).contains(&s))
    {
        return Err(BuildError::Spreads);
    }
    let preset = &base.preset;
    let tokens = tokens_for(&base.style, preset);
    let fits = library.fitting(preset, &base.style);
    let plan = Planner::new(&fits, preset, &tokens, options.seed)
        .ok_or(BuildError::NoLayouts)?
        .with_designs(options.designs, options.words, &base.style);
    let infos: Vec<&PhotoInfo> = photos.iter().map(|p| &p.info).collect();
    let mut left_out = Vec::new();
    let mut usable = Vec::new();
    for (i, p) in photos.iter().enumerate() {
        if plan.printable(&p.info) {
            usable.push(i);
        } else {
            left_out.push(LeftOut {
                photo: p.photo.id,
                why: LeftOutWhy::TooSmall,
            });
        }
    }
    if usable.is_empty() {
        return Err(BuildError::TooSmall);
    }
    let (usable, extras) = thin_bursts(photos, &usable);
    left_out.extend(extras);
    let times: Vec<Option<i64>> = usable.iter().map(|&i| photos[i].taken_ms).collect();
    let order: Vec<usize> = time_order(&times).into_iter().map(|k| usable[k]).collect();
    let times: Vec<Option<i64>> = order.iter().map(|&i| photos[i].taken_ms).collect();
    let mut chapters = if options.chapters.is_empty() {
        Chapters::split(&times)
    } else {
        Chapters::fit(&times, options.chapters.len())
    };
    let counts = match options.spreads.map(|s| s - extra) {
        Some(s) if s > order.len() => {
            return Err(BuildError::TooFewPhotos {
                photos: order.len(),
                most: order.len() + extra,
            });
        }
        Some(s) => {
            chapters.at_most(s);
            share_spreads(&chapters.sizes(), s)
        }
        None => {
            let density = options.density.unwrap_or(tokens.density);
            let sizes = chapters.sizes();
            let k = auto_spreads(&sizes, density, plan.hold);
            let k = within_plans(k, &sizes, &planned(&chapters, options), plan.hold);
            let most = MAX_SPREADS - extra;
            if k.iter().sum::<usize>() > most {
                chapters.at_most(most);
                share_spreads(&chapters.sizes(), most)
            } else {
                k
            }
        }
    };

    let mut out = Assembly::new(base, &plan, &tokens, photos, colors);
    if let Some(t) = title {
        out.title(t);
    }
    let names = planned(&chapters, options);
    let mut infos_out = Vec::new();
    for (c, range) in chapters.ranges.iter().enumerate() {
        let name = names[c].map_or_else(|| format!("Chapter {}", c + 1), |p| p.name.clone());
        let first = out.spreads.len();
        let placed_before = out.placed;
        let mut members = order[range.clone()].to_vec();
        let k = counts[c];
        out.no_room(&mut members, k * plan.hold, &mut left_out);
        out.chapter_colors(&members);
        let hero = (k >= 2 && members.len() <= (k - 1) * plan.hold + 1)
            .then(|| plan.hero(&members, &infos))
            .flatten();
        if let Some(h) = hero {
            members.retain(|&m| m != h);
            out.add(vec![h], true, &name, &mut left_out);
        }
        let group: Vec<PhotoInfo> = members.iter().map(|&i| photos[i].info.clone()).collect();
        for run in plan.groups(&group, k - usize::from(hero.is_some()), &out.used) {
            out.add(members[run].to_vec(), false, &name, &mut left_out);
        }
        infos_out.push(ChapterInfo {
            name,
            first,
            spreads: out.spreads.len() - first,
            photos: out.placed - placed_before,
        });
    }
    let Assembly {
        spreads,
        reports,
        low_ppi,
        next_id,
        ..
    } = out;
    let mut album = base.clone();
    album.spreads = spreads;
    album.next_id = next_id;
    Ok(Build {
        album,
        chapters: infos_out,
        spreads: reports,
        left_out,
        low_ppi,
    })
}

/// The blueprint chapter each chapter follows, if the options name any.
fn planned<'o>(chapters: &Chapters, options: &'o BuildOptions) -> Vec<Option<&'o ChapterPlan>> {
    if options.chapters.is_empty() {
        return vec![None; chapters.len()];
    }
    spaced(chapters.len(), options.chapters.len())
        .into_iter()
        .map(|i| options.chapters.get(i))
        .collect()
}

/// Spreads per chapter kept inside the blueprint's ranges, but never too few to hold the
/// chapter's photos and never more than it has photos.
fn within_plans(
    k: Vec<usize>,
    sizes: &[usize],
    plans: &[Option<&ChapterPlan>],
    hold: usize,
) -> Vec<usize> {
    k.into_iter()
        .zip(sizes)
        .zip(plans)
        .map(|((k, &n), p)| match p.and_then(|p| p.spreads) {
            Some((lo, hi)) => k
                .clamp(lo, hi.max(lo))
                .max(n.div_ceil(hold.max(1)))
                .min(n)
                .max(1),
            None => k,
        })
        .collect()
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
