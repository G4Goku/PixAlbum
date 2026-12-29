//! Auto Build: photos (time, size, stars, picks, faces, keep scores, bursts) to a first-draft
//! album. Each burst keeps its best shot (`prefer`). Chapters come from time gaps, spreads per chapter from the pacing or a requested count; a hero spread opens
//! each chapter, the other photos follow in time order in groups that suit the layouts, each
//! with its best layout and smart crops. Pure: the same seed gives the same album.

use std::collections::HashSet;

use album_doc::{Album, Element, MAX_SPREADS, PhotoFrame, Preset, Spread};

use crate::Library;
use crate::chapters::{ChapterPlan, Chapters, auto_spreads, share_spreads, spaced, time_order};
use crate::planner::Planner;
use crate::prefer::{thin_bursts, worth};
use crate::report::{
    Build, BuildError, BuildOptions, BuildPhoto, ChapterInfo, LeftOut, LeftOutWhy, LowPpi,
    SpreadReport,
};
use crate::score::{PhotoInfo, Ranked};
use crate::style::{Tokens, tokens_for};
use crate::title::{Title, title_elements};

/// The `template` and report layout of the title spread.
pub const TITLE: &str = "title";

/// Lays `photos` out as `base`'s spreads (its own spreads are replaced). Every photo is placed
/// once or listed in `left_out`.
pub fn build(
    base: &Album,
    photos: &[BuildPhoto],
    options: &BuildOptions,
    library: &Library,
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
    let plan = Planner::new(&fits, preset, &tokens, options.seed).ok_or(BuildError::NoLayouts)?;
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

    let mut out = Assembly::new(base, &plan, &tokens, photos);
    if let Some(t) = title {
        out.title(preset, t);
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
        let hero = (k >= 2 && members.len() <= (k - 1) * plan.hold + 1)
            .then(|| plan.hero(&members, &infos))
            .flatten();
        if let Some(h) = hero {
            members.retain(|&m| m != h);
            out.add(vec![h], true, &name, &mut left_out);
        }
        let group: Vec<PhotoInfo> = members.iter().map(|&i| photos[i].info.clone()).collect();
        for run in plan.groups(&group, k - usize::from(hero.is_some())) {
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

/// The spreads made so far.
struct Assembly<'p, 'a> {
    plan: &'p Planner<'a>,
    tokens: &'p Tokens,
    photos: &'p [BuildPhoto],
    dpi: f64,
    next_id: u32,
    /// Layout ids of the spreads just made, newest first.
    recent: Vec<String>,
    spreads: Vec<Spread>,
    reports: Vec<SpreadReport>,
    low_ppi: Vec<LowPpi>,
    placed: usize,
}

impl<'p, 'a> Assembly<'p, 'a> {
    fn new(
        base: &Album,
        plan: &'p Planner<'a>,
        tokens: &'p Tokens,
        photos: &'p [BuildPhoto],
    ) -> Self {
        Assembly {
            plan,
            tokens,
            photos,
            dpi: f64::from(base.preset.dpi),
            next_id: base.next_id.max(1),
            recent: Vec::new(),
            spreads: Vec::new(),
            reports: Vec::new(),
            low_ppi: Vec::new(),
            placed: 0,
        }
    }

    fn take_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id - 1
    }

    /// The title spread, before any other.
    fn title(&mut self, preset: &Preset, title: &Title) {
        let id = self.take_id();
        let elements = title_elements(preset, self.tokens, title, self.next_id);
        self.next_id += u32::try_from(elements.len()).expect("two text boxes at most");
        self.spreads.push(Spread {
            id,
            background: self.tokens.background.clone(),
            elements,
            template: Some(TITLE.to_owned()),
            chapter: None,
            design: None,
        });
        self.reports.push(SpreadReport {
            layout: TITLE.to_owned(),
            score: 100.0,
            min_ppi: f64::INFINITY,
            faces_cut: 0,
            faces_in_gutter: 0,
            hero: false,
        });
    }

    /// Leaves the least worth keeping out until `room` remain: not picked first, then fewest
    /// stars, then the lowest keep score, ties drawn by the seed so the gaps fall across the
    /// chapter.
    fn no_room(&self, members: &mut Vec<usize>, room: usize, left_out: &mut Vec<LeftOut>) {
        let Some(extra) = members.len().checked_sub(room).filter(|&e| e > 0) else {
            return;
        };
        let mut worst = members.clone();
        worst.sort_by_key(|&i| {
            let p = &self.photos[i];
            (worth(&p.info), self.plan.mix(u64::from(p.photo.id)), i)
        });
        let gone: HashSet<usize> = worst[..extra].iter().copied().collect();
        members.retain(|i| !gone.contains(i));
        left_out.extend(gone_sorted(&gone).into_iter().map(|i| LeftOut {
            photo: self.photos[i].photo.id,
            why: LeftOutWhy::NoRoom,
        }));
    }

    /// One spread for `group` (photo indices in time order). When no layout takes the group,
    /// its photo with the fewest pixels is left out and the rest tried again.
    fn add(
        &mut self,
        mut group: Vec<usize>,
        hero: bool,
        chapter: &str,
        left_out: &mut Vec<LeftOut>,
    ) {
        while !group.is_empty() {
            let infos: Vec<PhotoInfo> =
                group.iter().map(|&i| self.photos[i].info.clone()).collect();
            let recent: Vec<&str> = self.recent.iter().map(String::as_str).collect();
            if let Some(r) = self.plan.choose(&infos, &recent, self.spreads.len()) {
                self.push(&group, &r, hero, chapter);
                return;
            }
            let (k, _) = group
                .iter()
                .enumerate()
                .min_by_key(|&(k, &i)| {
                    let p = &self.photos[i].info;
                    (u64::from(p.width) * u64::from(p.height), k)
                })
                .expect("the group has photos");
            let gone = group.remove(k);
            left_out.push(LeftOut {
                photo: self.photos[gone].photo.id,
                why: LeftOutWhy::TooSmall,
            });
        }
    }

    fn push(&mut self, group: &[usize], r: &Ranked<'_>, hero: bool, chapter: &str) {
        let at = self.spreads.len();
        let id = self.take_id();
        let mut elements = Vec::with_capacity(r.slots.len());
        for (k, slot) in r.slots.iter().enumerate() {
            let photo = &self.photos[group[r.photos[k]]];
            let mut f = PhotoFrame::new(self.take_id(), slot.rect);
            f.photo = Some(photo.photo.clone());
            f.crop = r.crops[k].crop;
            f.border = self.tokens.border.clone();
            f.radius_mm = self.tokens.radius_mm;
            f.shadow = self.tokens.shadow.clone();
            elements.push(Element::Photo(f));
            if r.crops[k].ppi < self.dpi {
                self.low_ppi.push(LowPpi {
                    spread: at,
                    photo: photo.photo.id,
                    ppi: r.crops[k].ppi,
                });
            }
        }
        self.placed += elements.len();
        self.spreads.push(Spread {
            id,
            background: self.tokens.background.clone(),
            elements,
            template: Some(r.layout.id.clone()),
            chapter: Some(chapter.to_owned()),
            design: None,
        });
        self.reports.push(SpreadReport {
            layout: r.layout.id.clone(),
            score: r.score,
            min_ppi: r.crops.iter().map(|c| c.ppi).fold(f64::INFINITY, f64::min),
            faces_cut: r.crops.iter().map(|c| c.cut).sum(),
            faces_in_gutter: r.crops.iter().map(|c| c.in_gutter).sum(),
            hero,
        });
        self.recent.insert(0, r.layout.id.clone());
        self.recent.truncate(2);
    }
}

fn gone_sorted(gone: &HashSet<usize>) -> Vec<usize> {
    let mut v: Vec<usize> = gone.iter().copied().collect();
    v.sort_unstable();
    v
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
