//! PixAlbum's MCP server for Claude Code. It runs inside the app, on 127.0.0.1 only, over
//! Streamable HTTP with a bearer token, and offers seven compact tools:
//! - `status`: the open project, photo counts and jobs;
//! - `photos`: a page of photos as a short text table, with a filter, fields and sort;
//! - `mark`: rate, flag or label photos by id or filter, or undo;
//! - `deliver`: preflight or export an album with its saved export settings;
//! - `build`: Auto Build a new album, or rebuild one;
//! - `edit`: batched spread ops (swap, layout, text …) as one undo step;
//! - `view`: an album as a text outline.
//!
//! The filter and op syntax are resources. The tools are thin. Reads use `album-catalog` on
//! their own connection; marks, checks, exports and album changes go through the app
//! ([`Host`]), so they join its undo history and show at once, and exports run as the app's
//! own jobs. Album work is `album-library`'s. Token rules: `docs/architecture/mcp-design.md`.

mod albums;
#[cfg(test)]
mod budget_tests;
mod config;
mod deliver;
mod design;
#[cfg(test)]
mod fake;
mod host;
mod notes;
mod outline;
mod prompts;
mod server;
#[cfg(test)]
mod skill_tests;
mod text;
mod tools;
mod view;
mod view_check;
mod view_designs;
mod view_layouts;

pub use config::{McpConfig, connect_command, new_token, url};
pub use host::{
    AlbumBrief, Change, Changed, Checked, ClientNotes, Finding, Host, Marked, Note, OpenProject,
    PageMark, ProofStarted, Sheet, SheetOf, Started, Work,
};
pub use server::{Running, start};
pub use text::photo_id;
