//! What the app keeps between commands: the open project and its undo history, the open album,
//! the recent list, settings, background jobs, preview making, photo checks, the XMP sidecar writer and the
//! album saver.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use album_catalog::{Project, RecentList, SettingsFile};
use album_doc::{AlbumSession, AlbumStore, Saver, UserPresets};
use album_jobs::Jobs;
use album_library::{Analysis, MarkHistory, Previews, SavedLayouts, SidecarWriter, SpreadColors};

pub struct AppState {
    project: Mutex<Option<Project>>,
    /// Undo and redo of marks in the open project. Lock it after `project`, never before.
    marks: Mutex<MarkHistory>,
    /// The album being designed. Lock it after `project`, never before.
    album: Mutex<Option<OpenAlbum>>,
    recent: Mutex<RecentList>,
    settings: Mutex<SettingsFile>,
    jobs: Jobs,
    photos: PhotoServices,
    sidecars: SidecarWriter,
    albums: AlbumServices,
    /// Colours of spreads' photos, for album designs.
    colors: Arc<SpreadColors>,
    /// Where previews and thumbnails are cached (`<app cache>/previews`).
    cache_dir: PathBuf,
}

impl AppState {
    pub fn new(
        recent: RecentList,
        settings: SettingsFile,
        jobs: Jobs,
        photos: PhotoServices,
        sidecars: SidecarWriter,
        albums: AlbumServices,
        cache_dir: PathBuf,
    ) -> Self {
        Self {
            project: Mutex::new(None),
            marks: Mutex::new(MarkHistory::default()),
            album: Mutex::new(None),
            recent: Mutex::new(recent),
            settings: Mutex::new(settings),
            jobs,
            photos,
            sidecars,
            albums,
            colors: Arc::new(SpreadColors::new(cache_dir.clone())),
            cache_dir,
        }
    }

    /// The open project, if any. A panic in another command must not lock the user out, so a
    /// poisoned lock is taken over rather than propagated.
    pub fn project(&self) -> MutexGuard<'_, Option<Project>> {
        self.project.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn marks(&self) -> MutexGuard<'_, MarkHistory> {
        self.marks.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn album(&self) -> MutexGuard<'_, Option<OpenAlbum>> {
        self.album.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn recent(&self) -> MutexGuard<'_, RecentList> {
        self.recent.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn settings(&self) -> MutexGuard<'_, SettingsFile> {
        self.settings.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn jobs(&self) -> &Jobs {
        &self.jobs
    }

    pub fn previews(&self) -> &Previews {
        &self.photos.previews
    }

    /// Photo checks: sharpness, exposure, noise and bursts, from the previews.
    pub fn analysis(&self) -> &Analysis {
        &self.photos.analysis
    }

    pub fn sidecars(&self) -> &SidecarWriter {
        &self.sidecars
    }

    /// Writes album changes in the background. Never flush it while holding `album`: its
    /// callback takes that lock.
    pub fn saver(&self) -> &Saver {
        &self.albums.saver
    }

    /// Print sizes the user made, in the app's config folder.
    pub fn presets(&self) -> &UserPresets {
        &self.albums.presets
    }

    /// Layouts the user saved, in the app's config folder.
    pub fn layouts(&self) -> &SavedLayouts {
        &self.albums.layouts
    }

    /// Colours of spreads' photos, for album designs.
    pub fn colors(&self) -> &Arc<SpreadColors> {
        &self.colors
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }

    /// The user's own fonts, for every project (`<app config>/fonts`).
    pub fn own_fonts_dir(&self) -> &Path {
        &self.albums.fonts_dir
    }
}

/// The album saver, the user's print sizes and their saved layouts.
/// Background work on the open project's photos, on one shared worker pool.
pub struct PhotoServices {
    pub previews: Previews,
    pub analysis: Analysis,
}

pub struct AlbumServices {
    pub fonts_dir: PathBuf,
    pub saver: Saver,
    pub presets: UserPresets,
    pub layouts: SavedLayouts,
}

/// An open album and the project bundle it lives in.
pub struct OpenAlbum {
    pub store: AlbumStore,
    pub session: AlbumSession,
}
