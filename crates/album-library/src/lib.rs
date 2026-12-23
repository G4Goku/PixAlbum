//! PixAlbum library work, shared by the app's commands and the MCP server.
//! Import, previews, marking with undo, and XMP sidecar write-back. Time sync and relinking follow.

mod cache;
mod error;
mod import;
mod marking;
mod previews;
mod sidecars;
mod walk;

pub use cache::{CachedImage, cache_path};
pub use error::{LibraryError, Result};
pub use import::{ImportOptions, ImportSummary, import};
pub use marking::{MarkHistory, Marked, UNDO_LIMIT};
pub use previews::{Previews, ReadySink};
pub use sidecars::{ProblemSink, SidecarWriter, sidecar_path, write_sidecar};
