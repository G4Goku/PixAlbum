//! Client proofs (Step 11): an album drawn from the preview cache as low-resolution,
//! watermarked pages with the offline flipbook (`album_proof`), in `<album> proof N/` and its zip
//! beside the album's export folder. Each proof saves an album version and is recorded in the
//! bundle (`proofs/<album id>.json`). Originals are never read.

use std::path::{Path, PathBuf};
use std::thread;

use album_core::{Error, IpcError};
use album_doc::{Album, AlbumStore, now_ms};
use album_jobs::{JobHandle, JobKind};
use album_proof::package::WIDTH;
use album_proof::{
    ProofError, ProofJob, ProofProgress, ProofRound, load_book, make, page_count, proof_id,
    save_book,
};
use album_render::WithLooks;
use serde::Serialize;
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

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProofRoundView {
    pub n: u32,
    pub at_ms: f64,
    pub folder: String,
    pub zip: String,
    pub pages: u32,
    /// The folder is still where the proof put it.
    pub there: bool,
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ProofStarted {
    pub job: u32,
    pub round: u32,
    /// The folder the proof's folder and zip go in.
    pub folder: String,
}

/// The album's proofs, newest first.
#[tauri::command]
pub async fn proof_rounds(
    state: State<'_, AppState>,
    album: String,
) -> Result<Vec<ProofRoundView>, IpcError> {
    let (root, _) = project_of(&state)?;
    let mut rounds: Vec<ProofRoundView> = load_book(&root, &album)
        .rounds
        .into_iter()
        .map(|r| ProofRoundView {
            n: r.n,
            at_ms: r.at_ms,
            there: Path::new(&r.folder).join("index.html").is_file(),
            folder: r.folder,
            zip: r.zip,
            pages: r.pages.len() as u32,
        })
        .collect();
    rounds.sort_by_key(|r| std::cmp::Reverse(r.n));
    Ok(rounds)
}

/// Starts making the album's next proof.
#[tauri::command]
pub async fn proof_make(app: AppHandle, album: String) -> Result<ProofStarted, IpcError> {
    let state = app.state::<AppState>();
    Ok(start_proof(&app, &state, &album)?)
}

/// Shows proof `n`'s folder in the file manager.
#[tauri::command]
pub fn proof_open_folder(
    app: AppHandle,
    state: State<'_, AppState>,
    album: String,
    n: u32,
) -> Result<(), IpcError> {
    let (root, _) = project_of(&state)?;
    let book = load_book(&root, &album);
    let folder = book
        .rounds
        .iter()
        .find(|r| r.n == n)
        .map(|r| PathBuf::from(&r.folder))
        .filter(|f| f.join("index.html").is_file())
        .ok_or_else(|| Error::NotFound(format!("Proof {n} is no longer in its folder.")))?;
    app.opener()
        .open_path(folder.to_string_lossy(), None::<&str>)
        .map_err(|e| Error::Internal(format!("Could not open the folder: {e}")))?;
    Ok(())
}

/// Starts the proof job: the album as it is now, its next round number.
pub(crate) fn start_proof(
    app: &AppHandle,
    state: &AppState,
    album_id: &str,
) -> Result<ProofStarted, Error> {
    let (root, project) = project_of(state)?;
    let album = album_now(state, album_id)?;
    if album.spreads.is_empty() {
        return Err(Error::Conflict(
            "Add spreads to the album before making a proof.".into(),
        ));
    }
    let export = default_base(app, &project, &album)?;
    let base = export
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| Error::Internal("No folder for the proof.".into()))?;
    refuse_library_folder(state, &base)?;
    let fonts = fonts_dir(app)?;
    let book = load_book(&root, &album.id);
    let round = book.next_round();
    let previous = book.latest().cloned();
    let studio = state.settings().get().studio_name.clone();
    let job = state
        .jobs()
        .try_start(
            JobKind::Proof,
            page_count(&album) as u32,
            format!("Proofing {}", album.name),
        )
        .ok_or_else(|| Error::Conflict("A proof is already being made.".into()))?;
    let started = ProofStarted {
        job: job.id(),
        round,
        folder: base.to_string_lossy().into_owned(),
    };
    let app = app.clone();
    let made = Made {
        root,
        base,
        fonts,
        album,
        round,
        studio,
        previous,
    };
    thread::Builder::new()
        .name("pixalbum-proof".into())
        .spawn(move || made.run(&app, &job))
        .map_err(Error::internal)?;
    Ok(started)
}

/// What the proof thread needs.
struct Made {
    root: PathBuf,
    base: PathBuf,
    fonts: PathBuf,
    album: Album,
    round: u32,
    studio: String,
    /// The proof before this one, to mark what changed since.
    previous: Option<ProofRound>,
}

impl Made {
    fn run(self, app: &AppHandle, job: &JobHandle) {
        let started = std::time::Instant::now();
        let state = app.state::<AppState>();
        let images = album_previews(&state, &self.album, f64::from(WIDTH));
        if !images.missing.is_empty() {
            let ids: Vec<i64> = images.missing.iter().map(|&id| i64::from(id)).collect();
            make_again(app, &state, &ids);
            let n = ids.len();
            let s = if n == 1 { " has" } else { "s have" };
            job.fail(format!(
                "{n} photo{s} no preview yet. PixAlbum is making them: make the proof again in a minute."
            ));
            return;
        }
        let fonts = match drawing_fonts(&state, &self.fonts, &self.album) {
            Ok(fonts) => fonts,
            Err(e) => return job.fail(format!("Proof failed: {e}")),
        };
        let looks = looks_of(&state);
        let with = WithLooks {
            images: &images,
            looks: &looks,
        };
        let at_ms = now_ms();
        let id = proof_id(&self.album.id, self.round, at_ms);
        let spec = ProofJob {
            album: &self.album,
            images: &with,
            fonts: &fonts,
            base: &self.base,
            round: self.round,
            id: &id,
            studio: Some(self.studio.as_str()).filter(|s| !s.trim().is_empty()),
            at_ms,
            previous: self.previous.as_ref(),
        };
        match make(&spec, &Pages(job)).and_then(|made| self.record(made, id, at_ms)) {
            Ok(name) => {
                tracing::info!(album = %self.album.id, round = self.round, ms = started.elapsed().as_millis() as u64, "proof made");
                job.finish(format!("Proof {} ready: {name}", self.round));
            }
            Err(ProofError::Cancelled) => job.finish("Proof stopped."),
            Err(e) => {
                tracing::warn!(album = %self.album.id, error = %e, "proof failed");
                job.fail(format!("Proof failed: {e}"));
            }
        }
    }

    /// Saves the album version and the round; returns the folder's name.
    fn record(
        &self,
        made: album_proof::Made,
        id: String,
        at_ms: f64,
    ) -> Result<String, ProofError> {
        let label = format!("Proof {}", self.round);
        let version = AlbumStore::new(&self.root)
            .save_version(&self.album, &label, false, at_ms)
            .map(|v| v.file)
            .map_err(|e| ProofError::Write(e.to_string()))?;
        let mut book = load_book(&self.root, &self.album.id);
        book.rounds.push(ProofRound {
            n: self.round,
            id,
            at_ms,
            version,
            folder: made.folder.to_string_lossy().into_owned(),
            zip: made.zip.to_string_lossy().into_owned(),
            pages: made.pages,
        });
        save_book(&self.root, &self.album.id, &book)?;
        Ok(made
            .folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default())
    }
}

struct Pages<'a>(&'a JobHandle);

impl ProofProgress for Pages<'_> {
    fn cancelled(&self) -> bool {
        self.0.is_cancelled()
    }
    fn page_done(&self) {
        self.0.advance(1);
    }
}
