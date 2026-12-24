//! PixAlbum library work, shared by the app's commands and the MCP server.
//! Import, previews, marking with undo, XMP sidecar write-back, finding missing files, layout
//! suggestions for album spreads, and Auto Build.

mod auto_build;
mod cache;
mod error;
mod files;
mod import;
mod layouts;
mod marking;
mod previews;
mod saved_layouts;
mod sidecars;
mod walk;

/// Auto Build's pacing and blueprints, for the app's commands.
pub use album_layout::{Blueprint, Density, blueprints};
pub use auto_build::{
    BuildRequest, BuildSummary, PhotoChoice, Planned, build_edit, plan as plan_build,
};
pub use cache::{CachedImage, cache_path};
pub use error::{LibraryError, Result};
pub use files::{FileCheck, RelinkSummary, check_files, relink};
pub use import::{ImportOptions, ImportSummary, import};
pub use layouts::{
    MAX_BLANK, MAX_SUGGESTIONS, SuggestedFrame, Suggestion, apply as apply_layout, spread_layout,
    suggest as suggest_layouts,
};
pub use marking::{MarkHistory, Marked, UNDO_LIMIT};
pub use previews::{Previews, ReadySink};
pub use saved_layouts::{MAX_SAVED, SavedLayouts};
pub use sidecars::{ProblemSink, SidecarWriter, sidecar_path, write_sidecar};
