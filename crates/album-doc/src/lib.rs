//! PixAlbum album documents: the model (albums, spreads, elements), print presets, the event and
//! style catalogs, and reading/writing across format versions.

mod catalog;
mod edit;
mod error;
mod history;
mod migrate;
mod model;
mod preset;
mod session;
#[cfg(test)]
mod testing;

pub use catalog::{
    AlbumCatalog, EventType, OTHER_EVENT, StyleFamily, catalog, event_name, events, styles,
};
pub use edit::{Applied, Edit, apply};
pub use error::{DocError, Result};
pub use history::{HISTORY_LIMIT, History, Step};
pub use migrate::{album_from_json, album_to_json};
pub use model::{
    Album, Background, Crop, DEFAULT_BACKGROUND, Element, MAX_SPREADS, NewAlbum, PhotoFrame,
    PhotoRef, Rect, SCHEMA_VERSION, Shape, ShapeKind, Spread, Stroke, TextAlign, TextBox,
};
pub use preset::{
    Binding, ColorSpace, FileFormat, Preset, PresetGroup, Size, Unit, builtin_presets,
};
pub use session::AlbumSession;
