//! PixAlbum core: types shared by the desktop app, the CLI and the MCP server.

pub mod crash;
pub mod error;
pub mod info;
pub mod logging;

pub use error::{Error, ErrorCode, IpcError, Result};
pub use info::{AppInfo, BuildProfile};
