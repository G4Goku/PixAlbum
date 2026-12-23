//! PixAlbum catalog: the project bundle, its SQLite database and the queries over it.

mod civil;
mod db;
mod error;
mod filter;
mod photos;
mod previews;
mod project;
mod query;
mod recent;
#[cfg(test)]
mod test_photos;

pub use db::{Catalog, SCHEMA_VERSION};
pub use error::{CatalogError, Result};
pub use filter::{FILTER_HELP, Filter, FilterError, parse as parse_filter};
pub use photos::{Camera, NewPhoto, PhotoWriter, count_photos};
pub use previews::{
    PREVIEW_READY, PendingPreview, pending_previews, preview_key, set_preview_state,
};
pub use project::{BUNDLE_EXT, Project, ProjectInfo, folder_name, looks_cloud_synced};
pub use query::{LABELS, PhotoColumns, PhotoInfo, PhotoSort, list_photos, photo_info};
pub use recent::{RecentList, RecentProject};
