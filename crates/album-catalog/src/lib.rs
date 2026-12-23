//! PixAlbum catalog: the project bundle, its SQLite database and the queries over it.

mod db;
mod error;
mod project;
mod recent;

pub use db::{Catalog, SCHEMA_VERSION};
pub use error::{CatalogError, Result};
pub use project::{BUNDLE_EXT, Project, ProjectInfo, folder_name, looks_cloud_synced};
pub use recent::{RecentList, RecentProject};
