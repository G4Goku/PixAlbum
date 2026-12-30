//! The sample project: generated photos (`album_imaging::sample`) in their own folder beside the
//! user's projects, a project over them and, once the UI has imported them, one Auto-Built
//! album. A sample already made is simply opened again.

use std::fs;
use std::path::{Path, PathBuf};

use album_catalog::{Project, ProjectInfo};
use album_core::{Error, IpcError};
use album_doc::{NewAlbum, now_ms};
use album_imaging::sample::{SAMPLE_COUNT, sample_photo};
use album_library::{BuildRequest, DesignChoice, Mix, PhotoChoice, build_edit};
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, State};

use super::albums::{AlbumView, changed, project_store};
use super::layouts::with_catalog;
use super::project::{activate, default_parent};
use crate::commands::albums::close_album;
use crate::state::{AppState, OpenAlbum};

const FOLDER: &str = "Sample project";
const PROJECT: &str = "Sample";
const ALBUM: &str = "Sample wedding";
const PRESET: &str = "square-12";
const STYLE: &str = "royal-heritage";
const EVENT: &str = "wedding-kerala";

/// The sample project, opened.
#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SampleProject {
    pub project: ProjectInfo,
    /// The folder of generated photos, to import.
    pub photos: String,
    /// True when just made: import the photos, then `sample_album_build`.
    pub fresh: bool,
}

/// Opens the sample project, making it (photos and project) the first time.
#[tauri::command]
pub async fn sample_project_open(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SampleProject, IpcError> {
    let root = sample_root(&app)?;
    let made = tauri::async_runtime::spawn_blocking(move || prepare(&root))
        .await
        .map_err(Error::internal)??;
    let project = if made.fresh {
        Project::create(&made.root, PROJECT)
    } else {
        Project::open(&made.root.join(format!("{PROJECT}.pxa")))
    }
    .map_err(Error::from)?;
    tracing::info!(root = %made.root.display(), fresh = made.fresh, "sample project opened");
    Ok(SampleProject {
        project: activate(&app, &state, project)?,
        photos: made.photos.to_string_lossy().into_owned(),
        fresh: made.fresh,
    })
}

/// Makes the sample's album from every photo and opens it: one step to undo.
#[tauri::command]
pub async fn sample_album_build(state: State<'_, AppState>) -> Result<AlbumView, IpcError> {
    let preset = state
        .presets()
        .all()
        .into_iter()
        .find(|p| p.id == PRESET)
        .ok_or_else(|| Error::Internal(format!("the built-in size {PRESET} is missing")))?;
    let store = project_store(&state, "make the sample album")?;
    close_album(&state);
    let spec = NewAlbum {
        name: ALBUM.into(),
        event: EVENT.into(),
        style: STYLE.into(),
        preset,
        spreads: 1,
    };
    let session = store.create(spec, now_ms()).map_err(Error::from)?;
    *state.album() = Some(OpenAlbum { store, session });
    let request = BuildRequest {
        photos: PhotoChoice::Auto,
        min_stars: 0,
        density: None,
        spreads: None,
        blueprint: None,
        title: ALBUM.into(),
        subtitle: "14 June 2026".into(),
        seed: 1,
        designs: DesignChoice::Only(Mix::Simple),
        words: false,
    };
    Ok(with_catalog(&state, |open, catalog| {
        let (edit, label, summary) = build_edit(catalog, open.session.album(), &request, None)?;
        let message = open.session.edit(&[edit], Some(label), now_ms())?;
        tracing::info!(
            spreads = summary.spreads,
            photos = summary.photos,
            "sample album built"
        );
        Ok(changed(&state, open, message))
    })?)
}

fn sample_root(app: &AppHandle) -> Result<PathBuf, Error> {
    // Debug builds can keep the sample away from the user's own PixAlbum folder.
    #[cfg(debug_assertions)]
    if let Some(dir) = std::env::var_os("PIXALBUM_SAMPLE_DIR") {
        return Ok(PathBuf::from(dir).join(FOLDER));
    }
    Ok(default_parent(app)?.join(FOLDER))
}

#[derive(Debug)]
struct Prepared {
    root: PathBuf,
    photos: PathBuf,
    fresh: bool,
}

/// Writes the photos unless the project is already there. Each photo is written as `.tmp` and
/// renamed, so an interrupted run leaves no half photo that looks whole; a rerun writes again.
fn prepare(root: &Path) -> Result<Prepared, Error> {
    let photos = root.join("photos");
    if root.join(format!("{PROJECT}.pxa")).exists() {
        return Ok(Prepared {
            root: root.to_path_buf(),
            photos,
            fresh: false,
        });
    }
    fs::create_dir_all(&photos)?;
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get().min(8));
    std::thread::scope(|scope| -> Result<(), Error> {
        let handles: Vec<_> = (0..workers)
            .map(|w| {
                let photos = &photos;
                scope.spawn(move || -> Result<(), Error> {
                    for i in (w..SAMPLE_COUNT).step_by(workers) {
                        let photo = sample_photo(i);
                        let path = photos.join(&photo.name);
                        let tmp = path.with_extension("tmp");
                        fs::write(&tmp, &photo.jpeg)?;
                        fs::rename(&tmp, &path)?;
                    }
                    Ok(())
                })
            })
            .collect();
        for h in handles {
            h.join()
                .map_err(|_| Error::Internal("making a sample photo failed".into()))??;
        }
        Ok(())
    })?;
    Ok(Prepared {
        root: root.to_path_buf(),
        photos,
        fresh: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepare_writes_the_photos_once() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join(FOLDER);
        let made = prepare(&root).unwrap();
        assert!(made.fresh);
        let names: Vec<String> = fs::read_dir(&made.photos)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), SAMPLE_COUNT);
        assert!(names.iter().all(|n| n.ends_with(".jpg")), "{names:?}");

        // Once the project exists, nothing is made again.
        Project::create(&root, PROJECT).unwrap();
        let again = prepare(&root).unwrap();
        assert!(!again.fresh);
        assert_eq!(again.photos, made.photos);
    }
}
