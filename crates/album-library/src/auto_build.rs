//! Auto Build for the app and MCP: the photos the catalog gives for the user's choices, the
//! blueprint's chapters and the title, and the edit that lays the album out in one undo step.

use album_catalog::{BuildRow, Catalog, build_photos, format_day};
use album_doc::{Album, Edit, Element, PhotoRef, event_is_creative};
use album_layout::{
    Build, BuildOptions, BuildPhoto, ChapterInfo, Colors, Density, LeftOutWhy, Library, Mix, Title,
    Tokens, blueprint, build,
};

use crate::error::{LibraryError, Result};
use crate::layouts::photo_info;
use crate::spread_colors::SpreadColors;

/// Which photos to build from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum PhotoChoice {
    /// The picks when any match, else every photo not rejected.
    #[default]
    Auto,
    Picks,
    NotRejected,
    /// Photos not rejected that match a filter, e.g. `keyword:family or flag:pick`.
    Matching(String),
}

/// How much to use the album designs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DesignChoice {
    /// Creative for weddings and fashion, mixed for other events.
    #[default]
    Auto,
    Only(Mix),
}

impl DesignChoice {
    /// What it comes to for an event.
    pub fn mix(self, event: &str) -> Mix {
        match self {
            DesignChoice::Only(mix) => mix,
            DesignChoice::Auto if event_is_creative(event) => Mix::Creative,
            DesignChoice::Auto => Mix::Mixed,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct BuildRequest {
    pub photos: PhotoChoice,
    /// Only photos with at least this many stars; 0 for any.
    pub min_stars: u8,
    /// The pacing; the style's own when None.
    pub density: Option<Density>,
    /// Spreads in all, the title spread included; from the pacing when None.
    pub spreads: Option<u32>,
    /// A blueprint id (`assets/blueprints`), for chapter names and lengths.
    pub blueprint: Option<String>,
    /// The title spread's text; no title spread when blank.
    pub title: String,
    pub subtitle: String,
    /// The same seed gives the same album.
    pub seed: u64,
    pub designs: DesignChoice,
    /// Also designs with places for words; only when the user asked for words.
    pub words: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BuildSummary {
    /// Photos chosen to build from.
    pub photos: usize,
    /// They are the picks (what `Auto` took, or asked for).
    pub picks: bool,
    pub chapters: Vec<ChapterInfo>,
    pub spreads: usize,
    /// Left out: the spreads asked for hold fewer photos.
    pub no_room: usize,
    /// Left out: too few pixels to print at this size.
    pub too_small: usize,
    /// Left out: extra shots of a burst whose best (or picked or starred) shot is in.
    pub extras: usize,
    /// Placed below the print DPI.
    pub low_ppi: usize,
    /// The first photo's day, "24 December 2026".
    pub first_day: Option<String>,
    /// How much of the album designs it was built with.
    pub mix: Mix,
    /// Spreads laid out with one.
    pub designs: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Planned {
    pub build: Build,
    pub summary: BuildSummary,
}

/// The filter language for the user's choices; missing files never go in an album to print.
fn filter(request: &BuildRequest, flag: &str) -> String {
    let mut parts = vec!["not missing".to_owned(), flag.to_owned()];
    if request.min_stars > 0 {
        parts.push(format!("rating>={}", request.min_stars.min(5)));
    }
    parts.join(" and ")
}

/// The photos to build from, and whether they are the picks.
fn choose(catalog: &Catalog, request: &BuildRequest) -> Result<(Vec<BuildRow>, bool)> {
    let conn = catalog.conn();
    let picks = || build_photos(conn, &filter(request, "flag:pick"));
    let kept = || build_photos(conn, &filter(request, "not flag:reject"));
    let (rows, are_picks) = match &request.photos {
        PhotoChoice::Picks => (picks()?, true),
        PhotoChoice::NotRejected => (kept()?, false),
        PhotoChoice::Matching(f) => {
            let flag = format!("not flag:reject and ({f})");
            (build_photos(conn, &filter(request, &flag))?, false)
        }
        PhotoChoice::Auto => match picks()? {
            p if p.is_empty() => (kept()?, false),
            p => (p, true),
        },
    };
    if rows.is_empty() {
        let why = match &request.photos {
            PhotoChoice::Picks => {
                "No picks match: pick photos in the Library, or build from every photo not rejected."
                    .to_owned()
            }
            PhotoChoice::Matching(f) => format!("No photos match {f:?} (rejects left out)."),
            _ if request.min_stars > 0 => "No photos have that many stars: choose fewer.".to_owned(),
            _ => "No photos to build from: import some in the Library first.".to_owned(),
        };
        return Err(LibraryError::Invalid(why));
    }
    Ok((rows, are_picks))
}

/// A photo as the layout crate knows it.
pub(crate) fn build_photo(r: BuildRow) -> BuildPhoto {
    BuildPhoto {
        info: album_layout::PhotoInfo {
            keep: r.keep,
            burst: r.burst,
            ..photo_info(r.width, r.height, r.rating, r.pick)
        },
        taken_ms: r.taken_ms,
        photo: PhotoRef { id: r.id, fp: r.fp },
    }
}

/// Lays the chosen photos out as `base`'s spreads (its own are replaced), without changing it.
/// For a preview: album designs show only where their photos go.
pub fn plan(catalog: &Catalog, base: &Album, request: &BuildRequest) -> Result<Planned> {
    plan_with(catalog, base, request, None)
}

fn plan_with(
    catalog: &Catalog,
    base: &Album,
    request: &BuildRequest,
    colors: Option<&SpreadColors>,
) -> Result<Planned> {
    let (rows, picks) = choose(catalog, request)?;
    let chapters = match request.blueprint.as_deref() {
        Some(id) => blueprint(id)
            .ok_or_else(|| LibraryError::NotFound(format!("No blueprint {id}.")))?
            .chapter_plans(),
        None => Vec::new(),
    };
    let text = request.title.trim();
    let mix = request.designs.mix(&base.event);
    let options = BuildOptions {
        density: request.density,
        spreads: request.spreads.map(|s| s as usize),
        seed: request.seed,
        chapters,
        title: (!text.is_empty()).then(|| Title {
            text: text.to_owned(),
            subtitle: Some(request.subtitle.trim().to_owned()).filter(|s| !s.is_empty()),
        }),
        designs: mix,
        words: request.words,
    };
    let first_day = rows.iter().find_map(|r| r.taken_ms).map(format_day);
    let photos: Vec<BuildPhoto> = rows.into_iter().map(build_photo).collect();
    let look = colors.map(|c| |refs: &[Option<PhotoRef>], tokens: &Tokens| c.look(refs, tokens));
    let look = look.as_ref().map(|f| f as &Colors);
    let build = build(base, &photos, &options, Library::builtin(), look)
        .map_err(|err| LibraryError::Invalid(err.to_string()))?;
    let left = |why| build.left_out.iter().filter(|l| l.why == why).count();
    let summary = BuildSummary {
        photos: photos.len(),
        picks,
        chapters: build.chapters.clone(),
        spreads: build.album.spreads.len(),
        no_room: left(LeftOutWhy::NoRoom),
        too_small: left(LeftOutWhy::TooSmall),
        extras: left(LeftOutWhy::Extra),
        low_ppi: build.low_ppi.len(),
        first_day,
        mix,
        designs: build.spreads.iter().filter(|s| s.design).count(),
    };
    Ok(Planned { build, summary })
}

/// The edit that replaces `album`'s spreads with the build, and its undo label. Album designs
/// take their colours from the photos through `colors`; None shows their photo places only.
pub fn build_edit(
    catalog: &Catalog,
    album: &Album,
    request: &BuildRequest,
    colors: Option<&SpreadColors>,
) -> Result<(Edit, String, BuildSummary)> {
    let had_photos = album
        .spreads
        .iter()
        .flat_map(|s| &s.elements)
        .any(|e| matches!(e, Element::Photo(f) if f.photo.is_some()));
    let Planned { build, summary } = plan_with(catalog, album, request, colors)?;
    let label = if had_photos {
        "Rebuilt the spreads"
    } else {
        "Built the album"
    };
    let edit = Edit::ReplaceAll {
        album: Box::new(build.album),
    };
    Ok((edit, label.to_owned(), summary))
}

#[cfg(test)]
#[path = "auto_build_tests.rs"]
mod tests;
