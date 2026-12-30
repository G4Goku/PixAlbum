//! PixAlbum album documents: the model (albums, spreads, elements), print presets, the event and
//! style catalogs, edits with undo, and storage in the project bundle (atomic writes, saved
//! undo history, versions) across format versions.

mod adjust;
mod atomic;
mod catalog;
mod check;
mod cover;
mod custom_fonts;
mod edit;
mod edit_cover;
mod edit_elements;
mod edit_layout;
mod edit_spreads;
mod element;
mod error;
mod font_files;
mod fonts;
mod history;
mod look;
mod looks;
mod mask;
mod migrate;
mod model;
mod ornament;
mod preset;
mod refs;
mod saver;
mod session;
mod sfnt;
mod store;
#[cfg(test)]
mod testing;
#[cfg(any(test, feature = "testkit"))]
pub mod testkit;
mod user_presets;
mod versions;

pub use adjust::{Adjust, MAX_AMOUNT, MAX_EXPOSURE};
pub use atomic::write_atomic;
pub use catalog::{
    AlbumCatalog, EventType, OTHER_EVENT, StyleFamily, catalog, event_is_creative, event_name,
    events, styles,
};
pub use cover::{
    COVER_PRESET, Cover, CoverBox, CoverSpec, MAX_SPINE_MM, MIN_SPINE_MM, Paper, Zone,
    default_paper, paper, papers,
};
pub use custom_fonts::{CustomFonts, FONTS_DIR, FontEntry, is_font_id, keep_used_fonts};
pub use edit::{Applied, Edit, apply};
pub use edit_elements::MAX_ELEMENTS;
pub use error::{DocError, Result};
pub use font_files::{AddedFont, MAX_FONT_BYTES, add_font, remove_font};
pub use fonts::{FontCatalog, FontFamily, FontStyle, fonts};
pub use history::{HISTORY_LIMIT, History, Step};
pub use look::{LUT_SIZES, LookInfo, Lut, builtin_looks, builtin_lut, check_look_id, parse_cube};
pub use looks::{LOOKS_DIR, LookEntry, Looks, cube_title, slug_id};
pub use mask::{Blend, Brush, Fade, FadeEdge, FrameMask, MaskShape};
pub use migrate::{album_from_json, album_from_value, album_to_json};
pub use model::{
    Album, Background, Crop, DEFAULT_BACKGROUND, DesignMark, Element, MAX_SPREADS, NewAlbum,
    PageMark, PhotoFrame, PhotoRef, Rect, SCHEMA_VERSION, Shadow, Shape, ShapeKind, Spread, Stroke,
    TextAlign, TextBox, Texture,
};
pub use ornament::{
    Foil, Foils, Ornament, OrnamentCatalog, OrnamentKind, Pack, ornaments, strip_tiles,
};
pub use preset::{
    Binding, ColorSpace, FileFormat, Preset, PresetGroup, Size, Unit, builtin_presets,
};
pub use saver::{OnSaved, Saver, now_ms};
pub use session::AlbumSession;
pub use sfnt::prepare_font;
pub use store::{AlbumStore, AlbumSummary, Opened};
pub use user_presets::UserPresets;
pub use versions::{AUTO_KEEP, VersionInfo};
