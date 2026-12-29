//! Social carousels (Step 11.5): chosen spreads, and the front cover first, as 4:5 slides drawn
//! from the preview cache (`album_proof::carousel`), in `<album> carousel/` beside the album's
//! export folder. Originals are never read.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::thread;

use album_core::{Error, IpcError};
use album_doc::Album;
use album_jobs::{JobHandle, JobKind};
use album_proof::carousel::{CarouselJob, items, make, posts};
use album_proof::{ProofError, ProofProgress};
use album_render::WithLooks;
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::commands::export::{
    album_now, default_base, fonts_dir, project_of, refuse_library_folder,
};
use crate::commands::fonts::drawing_fonts;
use crate::commands::looks::looks_of;
use crate::protocol::make_again;
use crate::sheet::album_previews;
use crate::state::AppState;

/// A spread across two slides is drawn this many pixels wide.
const WIDTH: f64 = 2160.0;

/// The colour of the bands around the pictures.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum Band {
    White,
    Warm,
    Charcoal,
}

impl Band {
    fn rgb(self) -> [u8; 3] {
        match self {
            Band::White => [0xFF, 0xFF, 0xFF],
            Band::Warm => [0xF7, 0xF1, 0xEB],
            Band::Charcoal => [0x15, 0x14, 0x17],
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CarouselStarted {
    pub job: u32,
    pub slides: u32,
    pub posts: u32,
}

/// The latest carousel's folder, for Show folder.
#[derive(Default)]
pub struct CarouselSlot(Mutex<Option<PathBuf>>);

/// Starts a carousel of `spreads` (spread ids; all when empty), the front cover first when
/// `cover` and the album has one.
#[tauri::command]
pub async fn carousel_make(
    app: AppHandle,
    album: String,
    spreads: Vec<u32>,
    cover: bool,
    band: Band,
) -> Result<CarouselStarted, IpcError> {
    let state = app.state::<AppState>();
    Ok(start(&app, &state, &album, &spreads, cover, band)?)
}

/// Shows the latest carousel's folder in the file manager.
#[tauri::command]
pub fn carousel_show(app: AppHandle, slot: State<'_, CarouselSlot>) -> Result<(), IpcError> {
    let folder = slot
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
        .filter(|f| f.is_dir())
        .ok_or_else(|| Error::NotFound("That carousel is no longer in its folder.".into()))?;
    app.opener()
        .open_path(folder.to_string_lossy(), None::<&str>)
        .map_err(|e| Error::Internal(format!("Could not open the folder: {e}")))?;
    Ok(())
}

fn start(
    app: &AppHandle,
    state: &AppState,
    album_id: &str,
    spreads: &[u32],
    cover: bool,
    band: Band,
) -> Result<CarouselStarted, Error> {
    let (_, project) = project_of(state)?;
    let album = album_now(state, album_id)?;
    let indices = chosen(&album, spreads)?;
    let shown = items(&album, cover, &indices);
    let slides = shown.iter().map(|i| i.slides()).sum::<usize>() as u32;
    let post_count = posts(&shown).len() as u32;
    let export = default_base(app, &project, &album)?;
    let base = export
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| Error::Internal("No folder for the carousel.".into()))?;
    refuse_library_folder(state, &base)?;
    let fonts = fonts_dir(app)?;
    let studio = state.settings().get().studio_name.clone();
    let job = state
        .jobs()
        .try_start(
            JobKind::Carousel,
            shown.len() as u32,
            format!("Making a carousel of {}", album.name),
        )
        .ok_or_else(|| Error::Conflict("A carousel is already being made.".into()))?;
    let started = CarouselStarted {
        job: job.id(),
        slides,
        posts: post_count,
    };
    let work = Work {
        base,
        fonts,
        album,
        spreads: indices,
        cover,
        band,
        studio,
    };
    let app = app.clone();
    thread::Builder::new()
        .name("pixalbum-carousel".into())
        .spawn(move || work.run(&app, &job))
        .map_err(Error::internal)?;
    Ok(started)
}

/// Spread indices in album order for the ids asked for; every spread when none are.
pub(crate) fn chosen(album: &Album, ids: &[u32]) -> Result<Vec<usize>, Error> {
    if album.spreads.is_empty() {
        return Err(Error::Conflict("Add spreads to the album first.".into()));
    }
    let indices: Vec<usize> = album
        .spreads
        .iter()
        .enumerate()
        .filter(|(_, s)| ids.is_empty() || ids.contains(&s.id))
        .map(|(i, _)| i)
        .collect();
    if indices.is_empty() {
        return Err(Error::InvalidInput(
            "None of those spreads are in the album now.".into(),
        ));
    }
    Ok(indices)
}

/// What the carousel thread needs.
struct Work {
    base: PathBuf,
    fonts: PathBuf,
    album: Album,
    spreads: Vec<usize>,
    cover: bool,
    band: Band,
    studio: String,
}

impl Work {
    fn run(self, app: &AppHandle, job: &JobHandle) {
        let started = std::time::Instant::now();
        let state = app.state::<AppState>();
        let images = album_previews(&state, &self.album, WIDTH);
        if !images.missing.is_empty() {
            let ids: Vec<i64> = images.missing.iter().map(|&id| i64::from(id)).collect();
            make_again(app, &state, &ids);
            let n = ids.len();
            let s = if n == 1 { " has" } else { "s have" };
            job.fail(format!(
                "{n} photo{s} no preview yet. PixAlbum is making them: make the carousel again in a minute."
            ));
            return;
        }
        let fonts = match drawing_fonts(&state, &self.fonts, &self.album) {
            Ok(fonts) => fonts,
            Err(e) => return job.fail(format!("Carousel failed: {e}")),
        };
        let looks = looks_of(&state);
        let with = WithLooks {
            images: &images,
            looks: &looks,
        };
        let spec = CarouselJob {
            album: &self.album,
            images: &with,
            fonts: &fonts,
            base: &self.base,
            spreads: &self.spreads,
            cover: self.cover,
            band: self.band.rgb(),
            studio: Some(self.studio.as_str()).filter(|s| !s.trim().is_empty()),
        };
        match make(&spec, &Steps(job)) {
            Ok(made) => {
                let ms = started.elapsed().as_millis() as u64;
                tracing::info!(album = %self.album.id, slides = made.slides, ms, "carousel made");
                let name = made
                    .folder
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                *app.state::<CarouselSlot>()
                    .0
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = Some(made.folder);
                let posts = match made.posts {
                    1 => String::new(),
                    n => format!(", {n} posts"),
                };
                job.finish(format!(
                    "Carousel ready: {} slides{posts} in {name}",
                    made.slides
                ));
            }
            Err(ProofError::Cancelled) => job.finish("Carousel stopped."),
            Err(e) => {
                tracing::warn!(album = %self.album.id, error = %e, "carousel failed");
                job.fail(format!("Carousel failed: {e}"));
            }
        }
    }
}

struct Steps<'a>(&'a JobHandle);

impl ProofProgress for Steps<'_> {
    fn cancelled(&self) -> bool {
        self.0.is_cancelled()
    }
    fn page_done(&self) {
        self.0.advance(1);
    }
}
