//! PixAlbum's MCP server for Claude Code. It runs inside the app, on 127.0.0.1 only, over
//! Streamable HTTP with a bearer token, and offers three compact tools:
//! - `status`: the open project, photo counts and jobs;
//! - `photos`: a page of photos as a short text table, with a filter, fields and sort;
//! - `mark`: rate, flag or label photos by id or filter, or undo.
//!
//! The tools are thin. Reads use `album-catalog` on their own connection; marks go through the
//! app ([`Host`]), so they join its undo history and show in the Library at once. Token rules:
//! `docs/architecture/mcp-design.md`.

mod config;
#[cfg(test)]
mod fake;
mod host;
mod server;
mod text;
mod tools;

pub use config::{McpConfig, connect_command, new_token, url};
pub use host::{Host, Marked, OpenProject};
pub use server::{Running, start};
