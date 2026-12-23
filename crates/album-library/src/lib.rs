//! PixAlbum library work, shared by the app's commands and the MCP server.
//! This increment: import. Previews, marking with undo, time sync and relinking follow.

mod cache;
mod error;
mod import;
mod walk;

pub use cache::{CachedImage, cache_path};
pub use error::{LibraryError, Result};
pub use import::{ImportOptions, ImportSummary, import};
