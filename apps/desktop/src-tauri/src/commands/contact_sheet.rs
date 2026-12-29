//! Contact-sheet PDFs (Step 11.6): an album's spreads, or photos of the Library under their
//! file names, on A4 or A3 pages (`album_proof::contact`), beside the project's exports. Drawn
//! from the preview cache; originals are never read.

use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::thread;

use album_catalog::photo_sources;
use album_core::{Error, IpcError};
use album_doc::Album;
use album_jobs::{JobHandle, JobKind};
use album_proof::contact::{ContactJob, Contents, Density, make};
use album_proof::{ProofError, ProofProgress};
use album_render::{Fonts, Images, Paper, WithLooks};
use serde::{Deserialize, Serialize};
use specta::Type;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::commands::carousel::chosen;
use crate::commands::export::{
    album_now, fonts_dir, project_base, project_of, refuse_library_folder,
};
use crate::commands::fonts::drawing_fonts;
use crate::commands::looks::looks_of;
use crate::protocol::make_again;
use crate::sheet::{OneByOne, album_previews};
use crate::state::AppState;

/// Previews are picked for spreads drawn this many pixels wide, the most a page shows.
const WIDTH: f64 = 2160.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SheetPaper {
    A4,
    A3,
}

/// How large the pictures are, and so how many a page holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum SheetPictures {
    Large,
    Medium,
    Small,
}

/// The latest contact sheet, for Show file.
#[derive(Default)]
pub struct ContactSlot(Mutex<Option<PathBuf>>);

/// Starts a contact sheet of `spreads` (spread ids; all when empty), the cover first when
/// `cover` and the album has one, each marked PROOF when `proof`. Returns the job.
#[tauri::command]
pub async fn contact_sheet_spreads(
    app: AppHandle,
    album: String,
    spreads: Vec<u32>,
    cover: bool,
    proof: bool,
    paper: SheetPaper,
    pictures: SheetPictures,
) -> Result<u32, IpcError> {
    let state = app.state::<AppState>();
    let album = album_now(&state, &album)?;
    let spreads = chosen(&album, &spreads)?;
    let title = album.name.clone();
    let what = What::Spreads {
        album: Box::new(album),
        spreads,
        cover,
        proof,
    };
    Ok(start(&app, &state, what, title, paper, pictures)?)
}

/// Starts a contact sheet of photos `ids`, in that order. Returns the job.
#[tauri::command]
pub async fn contact_sheet_photos(
    app: AppHandle,
    ids: Vec<u32>,
    paper: SheetPaper,
    pictures: SheetPictures,
) -> Result<u32, IpcError> {
    let state = app.state::<AppState>();
    let (_, project) = project_of(&state)?;
    let named = named(&state, &ids)?;
    if named.is_empty() {
        return Err(Error::InvalidInput("Choose some photos for the contact sheet.".into()).into());
    }
    let title = format!("{project} photos");
    let what = What::Photos(named);
    Ok(start(&app, &state, what, title, paper, pictures)?)
}

/// Shows the latest contact sheet in the file manager.
#[tauri::command]
pub fn contact_sheet_show(app: AppHandle, slot: State<'_, ContactSlot>) -> Result<(), IpcError> {
    let file = slot
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
        .filter(|f| f.is_file())
        .ok_or_else(|| Error::NotFound("That contact sheet was moved or deleted.".into()))?;
    app.opener()
        .reveal_item_in_dir(file)
        .map_err(|e| Error::Internal(format!("Could not show the file: {e}")))?;
    Ok(())
}

/// The photos the catalog has among `ids`, with their file names.
fn named(state: &AppState, ids: &[u32]) -> Result<Vec<(u32, String)>, Error> {
    let ids: Vec<i64> = ids.iter().map(|&id| i64::from(id)).collect();
    let guard = state.project();
    let project = guard
        .as_ref()
        .ok_or_else(|| Error::Conflict("Open a project first.".into()))?;
    Ok(photo_sources(project.catalog().conn(), &ids)?
        .into_iter()
        .filter_map(|p| {
            let name = p.path.file_name()?.to_string_lossy().into_owned();
            Some((u32::try_from(p.id).ok()?, name))
        })
        .collect())
}

fn start(
    app: &AppHandle,
    state: &AppState,
    what: What,
    title: String,
    paper: SheetPaper,
    pictures: SheetPictures,
) -> Result<u32, Error> {
    let (_, project) = project_of(state)?;
    let base = project_base(app, &project)?;
    refuse_library_folder(state, &base)?;
    let fonts = fonts_dir(app)?;
    let studio = state.settings().get().studio_name.clone();
    let job = state
        .jobs()
        .try_start(
            JobKind::ContactSheet,
            what.contents().count() as u32,
            format!("Making a contact sheet of {title}"),
        )
        .ok_or_else(|| Error::Conflict("A contact sheet is already being made.".into()))?;
    let id = job.id();
    let work = Work {
        base,
        fonts,
        what,
        title,
        paper: match paper {
            SheetPaper::A4 => Paper::A4,
            SheetPaper::A3 => Paper::A3,
        },
        density: match pictures {
            SheetPictures::Large => Density::Large,
            SheetPictures::Medium => Density::Medium,
            SheetPictures::Small => Density::Small,
        },
        studio,
    };
    let app = app.clone();
    thread::Builder::new()
        .name("pixalbum-contact".into())
        .spawn(move || work.run(&app, &job))
        .map_err(Error::internal)?;
    Ok(id)
}

enum What {
    Spreads {
        album: Box<Album>,
        spreads: Vec<usize>,
        cover: bool,
        proof: bool,
    },
    Photos(Vec<(u32, String)>),
}

impl What {
    fn contents(&self) -> Contents<'_> {
        match self {
            What::Spreads {
                album,
                spreads,
                cover,
                proof,
            } => Contents::Spreads {
                album,
                spreads,
                cover: *cover,
                proof: *proof,
            },
            What::Photos(photos) => Contents::Photos(photos),
        }
    }
}

/// What the contact-sheet thread needs.
struct Work {
    base: PathBuf,
    fonts: PathBuf,
    what: What,
    title: String,
    paper: Paper,
    density: Density,
    studio: String,
}

impl Work {
    fn run(self, app: &AppHandle, job: &JobHandle) {
        let state = app.state::<AppState>();
        let looks = looks_of(&state);
        match &self.what {
            What::Spreads { album, .. } => {
                let images = album_previews(&state, album, WIDTH);
                if !images.missing.is_empty() {
                    let n = images.missing.len();
                    again(app, &state, &images.missing);
                    let s = if n == 1 { " has" } else { "s have" };
                    job.fail(format!(
                        "{n} photo{s} no preview yet. PixAlbum is making them: make the contact sheet again in a minute."
                    ));
                    return;
                }
                let with = WithLooks {
                    images: &images,
                    looks: &looks,
                };
                self.write(app, job, &with);
            }
            What::Photos(photos) => {
                let ids: Vec<u32> = photos.iter().map(|(id, _)| *id).collect();
                self.write(app, job, &OneByOne::new(&state, &ids));
            }
        }
    }

    fn write(&self, app: &AppHandle, job: &JobHandle, images: &dyn Images) {
        let started = std::time::Instant::now();
        let fonts = match &self.what {
            What::Spreads { album, .. } => {
                drawing_fonts(&app.state::<AppState>(), &self.fonts, album)
            }
            What::Photos(_) => Fonts::load(&self.fonts),
        };
        let fonts = match fonts {
            Ok(fonts) => fonts,
            Err(e) => return job.fail(format!("Contact sheet failed: {e}")),
        };
        let spec = ContactJob {
            of: self.what.contents(),
            title: &self.title,
            images,
            fonts: &fonts,
            base: &self.base,
            paper: self.paper,
            density: self.density,
            studio: Some(self.studio.as_str()).filter(|s| !s.trim().is_empty()),
        };
        match make(&spec, &Steps(job)) {
            Ok(made) => {
                let ms = started.elapsed().as_millis() as u64;
                tracing::info!(pages = made.pages, ms, "contact sheet made");
                let name = made
                    .file
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let s = if made.pages == 1 { "" } else { "s" };
                let mut line = format!("Contact sheet ready: {} page{s} in {name}", made.pages);
                if !made.without_preview.is_empty() {
                    let n = made.without_preview.len();
                    again(app, &app.state::<AppState>(), &made.without_preview);
                    let s = if n == 1 { "" } else { "s" };
                    line.push_str(&format!(". {n} photo{s} had no preview yet"));
                }
                *app.state::<ContactSlot>()
                    .0
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner) = Some(made.file);
                job.finish(line);
            }
            Err(ProofError::Cancelled) => job.finish("Contact sheet stopped."),
            Err(e) => {
                tracing::warn!(error = %e, "contact sheet failed");
                job.fail(format!("Contact sheet failed: {e}"));
            }
        }
    }
}

/// Queues the photos' previews to be made.
fn again(app: &AppHandle, state: &AppState, ids: &[u32]) {
    let ids: Vec<i64> = ids.iter().map(|&id| i64::from(id)).collect();
    make_again(app, state, &ids);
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
