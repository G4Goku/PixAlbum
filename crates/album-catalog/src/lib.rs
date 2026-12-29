//! PixAlbum catalog: the project bundle, its SQLite database and the queries over it.

mod analysis;
mod cameras;
mod civil;
mod db;
mod error;
mod files;
mod filter;
mod marks;
mod names;
mod photos;
mod previews;
mod project;
mod query;
mod recent;
mod rows;
mod settings;
#[cfg(test)]
mod test_photos;

pub use analysis::{
    AnalysisCounts, DUP, FAULTS, ISSUES, Measure, PendingAnalysis, ShootRow, Verdict,
    analysis_counts, pending_analysis, save_measures, save_verdicts, shoot_rows,
};
pub use cameras::{
    CameraInfo, MAX_OFFSET_MS, TimeShift, format_offset, list_cameras, match_moment,
    set_camera_offset,
};
pub use civil::{format_day, format_ms};
pub use db::{Catalog, SCHEMA_VERSION};
pub use error::{CatalogError, Result};
pub use files::{
    MissingPhoto, PhotoFile, PhotoSource, library_folders, missing_count, missing_photos,
    photo_files, photo_sources, relink_photos, set_missing,
};
pub use filter::{FILTER_HELP, Filter, FilterError, parse as parse_filter};
pub use marks::{MarkSet, Marks, photo_paths, read_marks, write_marks};
pub use names::{NameMatch, add_keyword, match_names};
pub use photos::{Camera, NewPhoto, PhotoWriter, count_photos};
pub use previews::{
    PREVIEW_READY, PendingPreview, pending_previews, preview_key, set_preview_state,
};
pub use project::{BUNDLE_EXT, Project, ProjectInfo, folder_name, looks_cloud_synced};
pub use query::{
    BuildRow, LABELS, LayoutPhoto, NOT_CHECKED, PhotoColumns, PhotoInfo, PhotoSort, build_photos,
    fingerprints, label_code, layout_photos, list_photos, photo_info,
};
pub use recent::{RecentList, RecentProject};
pub use rows::{LibraryCounts, PhotoPage, PhotoRow, count_matching, library_counts, photo_rows};
pub use settings::{MAX_STUDIO_NAME, Settings, SettingsFile};
