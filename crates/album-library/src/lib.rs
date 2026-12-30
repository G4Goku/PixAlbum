//! PixAlbum library work, shared by the app's commands and the MCP server.
//! Import, previews, photo checks, marking with undo, XMP sidecar write-back, finding missing files, layout
//! suggestions for album spreads, Auto Build, and Claude Code's edit ops.

mod album_check;
mod album_designs;
mod analysis;
mod analysis_shoot;
mod auto_build;
mod cache;
mod design;
mod design_ops;
mod design_words;
mod error;
mod files;
mod import;
mod layouts;
mod looks;
mod marking;
mod previews;
mod reflow;
mod saved_layouts;
mod shortlist;
mod sidecars;
mod spread_colors;
mod walk;

pub use album_check::{AlbumNotes, SpreadNote, check_album};
pub use album_designs::{album_designs, design, designs};
/// Auto Build's pacing, blueprints and styles, and saved layouts, for the app and MCP.
pub use album_layout::{
    Blueprint, Density, LayoutSpec, Mix, TITLE, blueprint, blueprints,
    for_event as blueprint_for_event, new_cover, styles_with_tokens,
};
pub use analysis::{ANALYSIS_VERSION, Analysis, ChangeSink};
pub use analysis_shoot::{BURST_GAP_MS, NO_TIME_NEIGHBOURS, judge_shoot};
pub use auto_build::{
    BuildRequest, BuildSummary, DesignChoice, PhotoChoice, Planned, build_edit, plan as plan_build,
};
pub use cache::{CachedImage, cache_path};
pub use design::{Choices, Designed, OpFailed, design_edits};
pub use design_ops::{
    AdjustSet, AdjustTarget, CropSet, DesignOp, FrameLook, LayoutPick, OPS_HELP, Spreads, TextLook,
    TextTarget, parse_op,
};
pub use error::{LibraryError, Result};
pub use files::{FileCheck, RelinkSummary, check_files, relink};
pub use import::{ImportOptions, ImportSummary, import};
pub use layouts::{
    FrameShown, MAX_BLANK, MAX_SUGGESTIONS, SuggestedFrame, Suggestion, apply as apply_layout,
    layout_shape, spread_layout, suggest as suggest_layouts,
};
pub use looks::{MAX_LOOK_BYTES, import_look, look_uses, project_looks, remove_look};
pub use marking::{MarkHistory, Marked, UNDO_LIMIT};
pub use previews::{Previews, ReadySink};
pub use reflow::{ReflowSummary, copy_name, reflow_album};
pub use saved_layouts::{MAX_SAVED, SavedLayouts};
pub use shortlist::{MAX_SHORTLIST, expand_shortlist, shortlist};
pub use sidecars::{ProblemSink, SidecarWriter, sidecar_path, write_sidecar};
pub use spread_colors::SpreadColors;
