//! The spreads of an album being built, one after another: the title, each chapter's opening
//! photo, and the runs of photos with a plain layout or an album design.

use std::collections::{HashMap, HashSet};

use album_doc::{Album, PhotoRef, Preset, Spread};

use crate::dress::{Look, Setting};
use crate::look::Palette;
use crate::planner::Planner;
use crate::prefer::worth;
use crate::report::{BuildPhoto, LeftOut, LeftOutWhy, LowPpi, Mix, SpreadReport};
use crate::score::{PhotoInfo, Ranked};
use crate::spread::{Group, arrange};
use crate::style::Tokens;
use crate::title::{Title, title_elements};

/// The `template` and report layout of the title spread.
pub const TITLE: &str = "title";

/// Colours for album designs from the photos on them (`album-library` reads the thumbnails).
pub type Colors<'c> = dyn Fn(&[Option<PhotoRef>], &Tokens) -> Look + 'c;

/// The spreads made so far.
pub(crate) struct Assembly<'p, 'a> {
    plan: &'p Planner<'a>,
    preset: &'p Preset,
    tokens: &'p Tokens,
    photos: &'p [BuildPhoto],
    colors: Option<&'p Colors<'p>>,
    /// The chapter's colours, so that its designs match.
    palette: Option<Palette>,
    pub next_id: u32,
    /// Layout ids of the spreads just made, newest first.
    recent: Vec<String>,
    /// How often the album uses each design.
    pub used: HashMap<String, usize>,
    pub spreads: Vec<Spread>,
    pub reports: Vec<SpreadReport>,
    pub low_ppi: Vec<LowPpi>,
    pub placed: usize,
}

impl<'p, 'a> Assembly<'p, 'a> {
    pub fn new(
        base: &'p Album,
        plan: &'p Planner<'a>,
        tokens: &'p Tokens,
        photos: &'p [BuildPhoto],
        colors: Option<&'p Colors<'p>>,
    ) -> Self {
        Assembly {
            plan,
            preset: &base.preset,
            tokens,
            photos,
            colors: colors.filter(|_| plan.share != Mix::Simple),
            palette: None,
            next_id: base.next_id.max(1),
            recent: Vec::new(),
            used: HashMap::new(),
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

    /// An empty spread in the style's colours.
    fn blank(&mut self) -> Spread {
        Spread {
            id: self.take_id(),
            background: self.tokens.background.clone(),
            elements: Vec::new(),
            template: None,
            chapter: None,
            design: None,
        }
    }

    /// The title spread, before any other.
    pub fn title(&mut self, title: &Title) {
        let mut spread = self.blank();
        spread.elements = title_elements(self.preset, self.tokens, title, self.next_id);
        spread.template = Some(TITLE.to_owned());
        self.next_id += u32::try_from(spread.elements.len()).expect("two text boxes at most");
        self.spreads.push(spread);
        self.reports.push(SpreadReport {
            layout: TITLE.to_owned(),
            score: 100.0,
            min_ppi: f64::INFINITY,
            faces_cut: 0,
            faces_in_gutter: 0,
            hero: false,
            design: false,
        });
    }

    /// Takes the colours of the chapter's album designs from its photos (indices).
    pub fn chapter_colors(&mut self, members: &[usize]) {
        self.palette = self.look(members).map(|l| l.palette);
    }

    fn look(&self, members: &[usize]) -> Option<Look> {
        let colors = self.colors?;
        Some(colors(&self.refs(members), self.tokens))
    }

    fn refs(&self, members: &[usize]) -> Vec<Option<PhotoRef>> {
        let photo = |&i: &usize| Some(self.photos[i].photo.clone());
        members.iter().map(photo).collect()
    }

    /// Leaves the least worth keeping out until `room` remain: not picked first, then fewest
    /// stars, then the lowest keep score, ties drawn by the seed so the gaps fall across the
    /// chapter.
    pub fn no_room(&self, members: &mut Vec<usize>, room: usize, left_out: &mut Vec<LeftOut>) {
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
    pub fn add(
        &mut self,
        mut group: Vec<usize>,
        hero: bool,
        chapter: &str,
        left_out: &mut Vec<LeftOut>,
    ) {
        while !group.is_empty() {
            let infos: Vec<PhotoInfo> =
                group.iter().map(|&i| self.photos[i].info.clone()).collect();
            let at = self.spreads.len();
            let design = (!hero && self.design_next())
                .then(|| self.plan.choose_design(&infos, &self.used, at))
                .flatten();
            if let Some(r) = design {
                *self.used.entry(r.layout.id.clone()).or_default() += 1;
                self.push(&group, &r, (hero, true), chapter);
                return;
            }
            let recent: Vec<&str> = self.recent.iter().map(String::as_str).collect();
            if let Some(r) = self.plan.choose(&infos, &recent, at) {
                self.push(&group, &r, (hero, false), chapter);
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

    /// Whether an album design is wanted next. A mixed album takes turns; the title and a
    /// chapter's opening photo count as plain.
    fn design_next(&self) -> bool {
        match self.plan.share {
            Mix::Simple => false,
            Mix::Creative => true,
            Mix::Mixed => !self.reports.last().is_some_and(|r| r.design),
        }
    }

    fn push(
        &mut self,
        members: &[usize],
        r: &Ranked<'_>,
        (hero, design): (bool, bool),
        chapter: &str,
    ) {
        let at = self.spreads.len();
        let mut spread = self.blank();
        let mut look = design.then(|| self.look(members)).flatten();
        if let (Some(look), Some(palette)) = (&mut look, &self.palette) {
            look.palette = palette.clone();
        }
        let group = Group {
            at: Vec::new(),
            photos: self.refs(members),
            adjust: vec![None; members.len()],
        };
        let with = Setting {
            preset: self.preset,
            tokens: self.tokens,
            look: look.as_ref(),
        };
        let made = arrange(&spread, r, &group, &with, self.next_id);
        self.next_id += u32::try_from(made.elements.len()).expect("a layout's few elements");
        let dpi = f64::from(self.preset.dpi);
        for (&i, crop) in r.photos.iter().zip(&r.crops).filter(|(_, c)| c.ppi < dpi) {
            self.low_ppi.push(LowPpi {
                spread: at,
                photo: self.photos[members[i]].photo.id,
                ppi: crop.ppi,
            });
        }
        self.placed += r.slots.len();
        spread.elements = made.elements;
        spread.background = made.background;
        spread.design = made.design;
        spread.template = Some(r.layout.id.clone());
        spread.chapter = Some(chapter.to_owned());
        self.spreads.push(spread);
        self.reports.push(SpreadReport {
            layout: r.layout.id.clone(),
            score: r.score,
            min_ppi: r.crops.iter().map(|c| c.ppi).fold(f64::INFINITY, f64::min),
            faces_cut: r.crops.iter().map(|c| c.cut).sum(),
            faces_in_gutter: r.crops.iter().map(|c| c.in_gutter).sum(),
            hero,
            design,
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
