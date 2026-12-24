//! PixAlbum's MCP server for Claude Code. It runs inside the app, on 127.0.0.1 only, over
//! Streamable HTTP with a bearer token, and offers four compact tools:
//! - `status`: the open project, photo counts and jobs;
//! - `photos`: a page of photos as a short text table, with a filter, fields and sort;
//! - `mark`: rate, flag or label photos by id or filter, or undo;
//! - `deliver`: preflight or export an album with its saved export settings.
//!
//! The tools are thin. Reads use `album-catalog` on their own connection; marks, checks and
//! exports go through the app ([`Host`]), so marks join its undo history and show in the
//! Library at once, and exports run as the app's own jobs. Token rules:
//! `docs/architecture/mcp-design.md`.

mod config;
mod deliver;
#[cfg(test)]
mod fake;
mod host;
mod server;
mod text;
mod tools;

pub use config::{McpConfig, connect_command, new_token, url};
pub use host::{AlbumBrief, Checked, Finding, Host, Marked, OpenProject, Started};
pub use server::{Running, start};
