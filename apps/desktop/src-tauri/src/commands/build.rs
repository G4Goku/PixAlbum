//! Auto Build: the blueprints to start from, a preview of what a build would make (for the open
//! album or the New album wizard's draft), and the build itself as one step to undo.

use album_core::{Error, IpcError};
use album_doc::{Album, NewAlbum, now_ms};
use album_library::{
    BuildRequest, BuildSummary, Density, DesignChoice, Mix, PhotoChoice, blueprints, build_edit,
    plan_build,
};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::State;

use crate::commands::albums::{AlbumView, changed};
use crate::commands::layouts::with_catalog;
use crate::state::AppState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum BuildPhotos {
    /// The picks when any match, else every photo not rejected.
    Auto,
    Picks,
    NotRejected,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Pacing {
    Airy,
    Balanced,
    Dense,
}

impl From<Pacing> for Density {
    fn from(p: Pacing) -> Self {
        match p {
            Pacing::Airy => Density::Airy,
            Pacing::Balanced => Density::Balanced,
            Pacing::Dense => Density::Dense,
        }
    }
}

impl From<Density> for Pacing {
    fn from(d: Density) -> Self {
        match d {
            Density::Airy => Pacing::Airy,
            Density::Balanced => Pacing::Balanced,
            Density::Dense => Pacing::Dense,
        }
    }
}

/// How much to use the album designs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum BuildDesigns {
    /// Creative for weddings and fashion, mixed for other events.
    Auto,
    /// A design wherever one suits the photos.
    Creative,
    /// Designs and plain layouts in turns.
    Mixed,
    /// Plain layouts only.
    Simple,
}

impl From<BuildDesigns> for DesignChoice {
    fn from(d: BuildDesigns) -> Self {
        match d {
            BuildDesigns::Auto => DesignChoice::Auto,
            BuildDesigns::Creative => DesignChoice::Only(Mix::Creative),
            BuildDesigns::Mixed => DesignChoice::Only(Mix::Mixed),
            BuildDesigns::Simple => DesignChoice::Only(Mix::Simple),
        }
    }
}

impl From<Mix> for BuildDesigns {
    fn from(m: Mix) -> Self {
        match m {
            Mix::Creative => BuildDesigns::Creative,
            Mix::Mixed => BuildDesigns::Mixed,
            Mix::Simple => BuildDesigns::Simple,
        }
    }
}

/// What the user chose in the Auto Build form.
#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BuildChoice {
    pub photos: BuildPhotos,
    /// 0 for any.
    pub min_stars: u8,
    /// The style's own when None.
    pub pacing: Option<Pacing>,
    /// Spreads in all, the title spread included; from the pacing when None.
    pub spreads: Option<u32>,
    pub blueprint: Option<String>,
    /// No title spread when blank.
    pub title: String,
    pub subtitle: String,
    /// The same seed gives the same album.
    pub seed: u32,
    pub designs: BuildDesigns,
    /// Also designs with places for words.
    pub words: bool,
}

impl From<BuildChoice> for BuildRequest {
    fn from(c: BuildChoice) -> Self {
        BuildRequest {
            photos: match c.photos {
                BuildPhotos::Auto => PhotoChoice::Auto,
                BuildPhotos::Picks => PhotoChoice::Picks,
                BuildPhotos::NotRejected => PhotoChoice::NotRejected,
            },
            min_stars: c.min_stars,
            density: c.pacing.map(Density::from),
            spreads: c.spreads,
            blueprint: c.blueprint,
            title: c.title,
            subtitle: c.subtitle,
            seed: u64::from(c.seed),
            designs: c.designs.into(),
            words: c.words,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BuildPreview {
    /// Photos chosen to build from.
    pub photos: u32,
    /// They are the picks.
    pub picks: bool,
    pub chapters: Vec<BuildChapter>,
    pub spreads: u32,
    /// Left out because the spreads asked for hold fewer.
    pub no_room: u32,
    /// Left out with too few pixels to print at this size.
    pub too_small: u32,
    /// Left out: extra shots of a burst whose best (or picked or starred) shot is in.
    pub extras: u32,
    /// Placed below the print DPI.
    pub low_ppi: u32,
    /// The first photo's day, "24 December 2026".
    pub first_day: Option<String>,
    /// How much of the album designs it uses (never auto), and on how many spreads.
    pub designs: BuildDesigns,
    pub design_spreads: u32,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BuildChapter {
    pub name: String,
    pub spreads: u32,
    pub photos: u32,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BlueprintItem {
    pub id: String,
    pub name: String,
    /// Event types it is the default for.
    pub events: Vec<String>,
    pub pacing: Pacing,
    /// The title with `{key}` for each field, e.g. `{bride} & {groom}`.
    pub title: String,
    pub fields: Vec<BlueprintField>,
    /// Chapter titles in order.
    pub chapters: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BlueprintField {
    pub key: String,
    pub label: String,
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn preview(s: BuildSummary) -> BuildPreview {
    BuildPreview {
        photos: count(s.photos),
        picks: s.picks,
        chapters: s
            .chapters
            .into_iter()
            .map(|c| BuildChapter {
                name: c.name,
                spreads: count(c.spreads),
                photos: count(c.photos),
            })
            .collect(),
        spreads: count(s.spreads),
        no_room: count(s.no_room),
        too_small: count(s.too_small),
        extras: count(s.extras),
        low_ppi: count(s.low_ppi),
        first_day: s.first_day,
        designs: s.mix.into(),
        design_spreads: count(s.designs),
    }
}

/// The blueprints Auto Build can follow.
#[tauri::command]
pub async fn build_blueprints() -> Result<Vec<BlueprintItem>, IpcError> {
    Ok(blueprints()
        .iter()
        .map(|b| BlueprintItem {
            id: b.id.clone(),
            name: b.name.clone(),
            events: b.events.clone(),
            pacing: b.pacing.into(),
            title: b.title.text.clone(),
            fields: b
                .title
                .fields
                .iter()
                .map(|f| BlueprintField {
                    key: f.key.clone(),
                    label: f.label.clone(),
                })
                .collect(),
            chapters: b.chapters.iter().map(|c| c.title.clone()).collect(),
        })
        .collect())
}

/// What building would make: for the New album wizard's draft when `spec` is given, else for
/// the open album. Changes nothing.
#[tauri::command]
pub async fn album_build_preview(
    state: State<'_, AppState>,
    choice: BuildChoice,
    spec: Option<NewAlbum>,
) -> Result<BuildPreview, IpcError> {
    let request = BuildRequest::from(choice);
    let summary = match spec {
        Some(spec) => {
            let base = Album::new("preview".into(), NewAlbum { spreads: 1, ..spec }, 0.0)
                .map_err(Error::from)?;
            let guard = state.project();
            let project = guard
                .as_ref()
                .ok_or_else(|| Error::Conflict("Open a project to build an album.".into()))?;
            plan_build(project.catalog(), &base, &request)
                .map_err(Error::from)?
                .summary
        }
        None => with_catalog(&state, |open, catalog| {
            Ok(plan_build(catalog, open.session.album(), &request)?.summary)
        })?,
    };
    Ok(preview(summary))
}

/// Lays the open album out from the chosen photos, replacing its spreads, as one step to undo.
#[tauri::command]
pub async fn album_build(
    state: State<'_, AppState>,
    choice: BuildChoice,
) -> Result<AlbumView, IpcError> {
    let request = BuildRequest::from(choice);
    Ok(with_catalog(&state, |open, catalog| {
        let (edit, label, summary) = build_edit(
            catalog,
            open.session.album(),
            &request,
            Some(state.colors().as_ref()),
        )?;
        let message = open.session.edit(&[edit], Some(label), now_ms())?;
        tracing::info!(
            spreads = summary.spreads,
            photos = summary.photos,
            "album built"
        );
        Ok(changed(&state, open, message))
    })?)
}
