//! Export of an album to print files: settings (kept per album in the project bundle),
//! preflight, the export job and showing the folder. An export reads originals only and writes
//! only into its own folder, never into a folder photos were imported from.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::thread;

use album_catalog::{library_folders, photo_sources};
use album_core::{Error, IpcError};
use album_doc::{Album, Background, Element, now_ms};
use album_export::cover::{cover_checks, on_cover};
use album_export::folder::export_folder;
use album_export::manifest::MANIFEST;
use album_export::naming::safe;
use album_export::preflight::{Issue, Level, PhotoFacts, preflight, selected};
use album_export::report::{Made, write_report};
use album_export::run::{Export, Limits, Progress, run};
use album_export::settings::{ExportSettings, load_settings, save_settings};
use album_export::source::{Source, Sources, upright_size};
use album_export::tone::{consistency, frame_tones};
use album_jobs::{JobHandle, JobKind};
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::commands::albums::project_store;
use crate::state::AppState;

/// An album's export settings and where its files go by default.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportSetup {
    pub settings: ExportSettings,
    /// `<home>\PixAlbum Exports\<project>\<album>`; a folder holding other files gets " (2)".
    pub folder: String,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportStarted {
    pub job: u32,
    /// The folder the files go to.
    pub folder: String,
}

#[tauri::command]
pub async fn export_setup(
    app: AppHandle,
    state: State<'_, AppState>,
    album: String,
) -> Result<ExportSetup, IpcError> {
    let (root, project) = project_of(&state)?;
    let album = album_now(&state, &album)?;
    let folder = export_folder(&default_base(&app, &project, &album)?);
    Ok(ExportSetup {
        settings: load_settings(&root, &album),
        folder: folder.to_string_lossy().into_owned(),
    })
}

#[tauri::command]
pub async fn export_settings_save(
    state: State<'_, AppState>,
    album: String,
    settings: ExportSettings,
) -> Result<(), IpcError> {
    let (root, _) = project_of(&state)?;
    save_settings(&root, &album_now(&state, &album)?.id, &settings).map_err(invalid)?;
    Ok(())
}

/// What would print wrong with these settings: errors stop an export, warnings do not.
#[tauri::command]
pub async fn export_preflight(
    state: State<'_, AppState>,
    album: String,
    settings: ExportSettings,
) -> Result<Vec<Issue>, IpcError> {
    let album = album_now(&state, &album)?;
    Ok(issues(&state, &album, &settings)?.0)
}

/// Saves the settings and starts the export job. `folder` overrides the default folder.
#[tauri::command]
pub async fn export_start(
    app: AppHandle,
    state: State<'_, AppState>,
    album: String,
    settings: ExportSettings,
    folder: Option<String>,
) -> Result<ExportStarted, IpcError> {
    Ok(start(&app, &state, &album, settings, folder, true)?)
}

/// The issues of the spreads these settings export, and where the album's originals are.
pub(crate) fn issues(
    state: &AppState,
    album: &Album,
    settings: &ExportSettings,
) -> Result<(Vec<Issue>, CatalogSources), Error> {
    settings.check().map_err(invalid)?;
    let (facts, sources) = photos_of(state, album)?;
    let looks = super::looks::looks_of(state);
    let fonts = super::fonts::fonts_of(state);
    let mut all = preflight(album, settings.dpi, &facts, &looks, &fonts);
    all.extend(tone_issues(state, album, &settings.spreads, &looks));
    if settings.cover
        && let Some(view) = album.cover_view()
    {
        let mut found = preflight(&view, settings.dpi, &facts, &looks, &fonts);
        found.extend(tone_issues(state, &view, &[], &looks));
        all.extend(on_cover(found));
        all.extend(cover_checks(album));
    }
    // Stable, so each spread's own issues keep their order; album-wide ones stay first.
    all.sort_by_key(|i| i.spread.map_or(0, |s| s + 1));
    Ok((selected(all, album, &settings.spreads), sources))
}

/// Photos clearly out of tone with the rest of their spread, measured as they print from the
/// cached thumbnails (`spreads` holds spread ids; empty means all).
fn tone_issues(
    state: &AppState,
    album: &Album,
    spreads: &[u32],
    looks: &album_doc::Looks,
) -> Vec<Issue> {
    let indices: Vec<usize> = album
        .spreads
        .iter()
        .enumerate()
        .filter(|(_, s)| spreads.is_empty() || spreads.contains(&s.id))
        .map(|(i, _)| i)
        .collect();
    let thumbs = crate::sheet::thumbnails(state, album, &indices);
    let images = album_render::WithLooks {
        images: &thumbs,
        looks,
    };
    let started = std::time::Instant::now();
    let tones = frame_tones(album, spreads, &images);
    let found = consistency(album, &tones);
    tracing::info!(
        frames = tones.len(),
        ms = started.elapsed().as_millis() as u64,
        "tone check"
    );
    found
}

/// Starts the export job, after saving the settings when `save` is set (Claude's exports leave
/// them as they are). `folder` overrides the default folder.
pub(crate) fn start(
    app: &AppHandle,
    state: &AppState,
    album: &str,
    settings: ExportSettings,
    folder: Option<String>,
    save: bool,
) -> Result<ExportStarted, Error> {
    settings.output_profile().map_err(invalid)?;
    let (root, project) = project_of(state)?;
    let album = album_now(state, album)?;
    let base = match folder {
        Some(f) if !f.trim().is_empty() => PathBuf::from(f),
        _ => default_base(app, &project, &album)?,
    };
    let folder = export_folder(&base);
    refuse_library_folder(state, &folder)?;
    let (issues, sources) = issues(state, &album, &settings)?;
    let errors: Vec<&Issue> = issues.iter().filter(|i| i.level == Level::Error).collect();
    if let Some(first) = errors.first() {
        return Err(Error::Conflict(format!(
            "Fix {} problem(s) before exporting. {}.",
            errors.len(),
            first.message()
        )));
    }
    if save {
        save_settings(&root, &album.id, &settings).map_err(invalid)?;
    }
    let fonts = fonts_dir(app)?;
    let looks = album_library::project_looks(&root);
    let own_fonts = album_doc::CustomFonts::load(Some(&root), state.own_fonts_dir());
    let selected = album
        .spreads
        .iter()
        .filter(|s| settings.spreads.is_empty() || settings.spreads.contains(&s.id))
        .count() as u32;
    let job = state
        .jobs()
        .try_start(
            JobKind::Export,
            selected,
            format!("Exporting {}", album.name),
        )
        .ok_or_else(|| Error::Conflict("An export is already running.".into()))?;
    let started = ExportStarted {
        job: job.id(),
        folder: folder.to_string_lossy().into_owned(),
    };
    let warnings: Vec<String> = issues.iter().map(Issue::message).collect();
    let made_by = format!("PixAlbum {}", app.package_info().version);
    thread::Builder::new()
        .name("pixalbum-export".into())
        .spawn(move || {
            let export = Export { album: &album, settings: &settings, folder: &folder, sources: &sources, fonts_dir: Some(&fonts), looks: &looks, fonts: &own_fonts, limits: Limits::default() };
            let result = run(&export, &JobProgress(&job)).and_then(|outcome| {
                write_report(&folder, &album, &settings, &outcome, &warnings, &Made { app: &made_by, at_ms: now_ms() })?;
                Ok(outcome)
            });
            match result {
                Ok(o) => {
                    tracing::info!(album = %album.id, written = o.written, reused = o.reused, seconds = o.seconds, "export done");
                    let name = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                    let n = o.written + o.reused;
                    let s = if n == 1 { "" } else { "s" };
                    job.finish(format!("{n} spread{s} exported to {name}"));
                }
                Err(album_export::Error::Cancelled) => job.finish("Export stopped. Finished spreads are kept; export again to continue."),
                Err(e) => {
                    tracing::warn!(album = %album.id, error = %e, "export failed");
                    job.fail(format!("Export failed: {e}"));
                }
            }
        })
        .map_err(Error::internal)?;
    Ok(started)
}

/// Shows an export folder in the file manager.
#[tauri::command]
pub fn export_open_folder(app: AppHandle, folder: String) -> Result<(), IpcError> {
    if !Path::new(&folder).join(MANIFEST).is_file() {
        return Err(Error::NotFound("That folder holds no PixAlbum export.".into()).into());
    }
    app.opener()
        .open_path(folder, None::<&str>)
        .map_err(Error::internal)?;
    Ok(())
}

struct JobProgress<'a>(&'a JobHandle);

impl Progress for JobProgress<'_> {
    fn is_cancelled(&self) -> bool {
        self.0.is_cancelled()
    }
    fn spread_done(&self) {
        self.0.advance(1);
    }
}

/// Originals by photo id, from the catalog.
pub(crate) struct CatalogSources(HashMap<u32, Source>);

impl Sources for CatalogSources {
    fn source(&self, photo: u32) -> Option<Source> {
        self.0.get(&photo).cloned()
    }
}

fn invalid(e: album_export::Error) -> Error {
    match e {
        album_export::Error::Settings(m) | album_export::Error::Profile(m) => {
            Error::InvalidInput(m)
        }
        e => Error::Internal(e.to_string()),
    }
}

/// The bundle root and the project's name.
pub(crate) fn project_of(state: &AppState) -> Result<(PathBuf, String), Error> {
    let guard = state.project();
    let project = guard
        .as_ref()
        .ok_or_else(|| Error::Conflict("Open a project to export.".into()))?;
    Ok((project.root().to_path_buf(), project.name().to_owned()))
}

/// The album as it is now: the open one with its latest edits, or as last saved.
pub(crate) fn album_now(state: &AppState, id: &str) -> Result<Album, Error> {
    if let Some(open) = state
        .album()
        .as_ref()
        .filter(|o| o.session.album().id == id)
    {
        return Ok(open.session.album().clone());
    }
    Ok(project_store(state, "export")?.read_saved(id)?)
}

/// What the catalog knows of the album's photos, and where their originals are. A file that
/// is gone now counts as missing even before the next check.
fn photos_of(
    state: &AppState,
    album: &Album,
) -> Result<(HashMap<u32, PhotoFacts>, CatalogSources), Error> {
    let mut ids: Vec<i64> = Vec::new();
    for spread in album.all_spreads() {
        if let Background::Image { photo, .. } = &spread.background {
            ids.push(i64::from(photo.id));
        }
        for e in &spread.elements {
            if let Element::Photo(f) = e
                && let Some(p) = &f.photo
            {
                ids.push(i64::from(p.id));
            }
        }
    }
    ids.sort_unstable();
    ids.dedup();
    let found = {
        let guard = state.project();
        let project = guard
            .as_ref()
            .ok_or_else(|| Error::Conflict("Open a project to export.".into()))?;
        photo_sources(project.catalog().conn(), &ids)?
    };
    let mut facts = HashMap::new();
    let mut sources = HashMap::new();
    for p in found {
        let id = p.id as u32;
        let (width, height) = upright_size(p.width, p.height, p.orientation);
        let missing = p.missing || !p.path.is_file();
        facts.insert(
            id,
            PhotoFacts {
                width,
                height,
                missing,
            },
        );
        sources.insert(
            id,
            Source {
                path: p.path,
                orientation: p.orientation,
            },
        );
    }
    Ok((facts, CatalogSources(sources)))
}

pub(crate) fn default_base(
    app: &AppHandle,
    project: &str,
    album: &Album,
) -> Result<PathBuf, Error> {
    Ok(project_base(app, project)?.join(safe(&album.name)))
}

/// The folder the project's exports, proofs and sheets go in.
pub(crate) fn project_base(app: &AppHandle, project: &str) -> Result<PathBuf, Error> {
    // Debug builds can keep test exports away from the user's own export folder.
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("PIXALBUM_EXPORTS_DIR") {
        return Ok(PathBuf::from(dir).join(safe(project)));
    }
    // The home folder, not Pictures: Pictures is often synced to the cloud (OneDrive), which
    // would upload every print file.
    let home = app.path().home_dir().map_err(Error::internal)?;
    Ok(home.join("PixAlbum Exports").join(safe(project)))
}

/// Exports never go into (or below) a folder photos were imported from.
pub(crate) fn refuse_library_folder(state: &AppState, folder: &Path) -> Result<(), Error> {
    let folders = {
        let guard = state.project();
        let project = guard
            .as_ref()
            .ok_or_else(|| Error::Conflict("Open a project to export.".into()))?;
        library_folders(project.catalog().conn())?
    };
    let key = |p: &Path| {
        p.to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_lowercase()
    };
    let dest = key(folder);
    if let Some(f) = folders.iter().find(|f| {
        let f = key(f);
        dest == f || dest.starts_with(&format!("{f}\\"))
    }) {
        return Err(Error::InvalidInput(format!(
            "Choose a folder outside your photo folders ({}).",
            f.display()
        )));
    }
    Ok(())
}

/// The bundled fonts: the app's resources, or the repository's in a debug build.
pub(crate) fn fonts_dir(app: &AppHandle) -> Result<PathBuf, Error> {
    let bundled = app
        .path()
        .resource_dir()
        .map(|d| d.join("fonts"))
        .ok()
        .filter(|d| d.join("fonts.json").is_file());
    #[cfg(debug_assertions)]
    let bundled = bundled
        .or_else(|| Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/fonts")));
    bundled.ok_or_else(|| Error::Internal("the app's fonts are missing; reinstall PixAlbum".into()))
}
