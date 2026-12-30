//! The event types and style families a new album can start from, shipped as data in
//! `assets/events.json` and `assets/styles.json` (from `docs/product/events-and-templates.md`).

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use specta::Type;

const EVENTS_JSON: &str = include_str!("../../../assets/events.json");
const STYLES_JSON: &str = include_str!("../../../assets/styles.json");
/// The event of albums that fit no listed type.
pub const OTHER_EVENT: &str = "other";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct EventType {
    pub id: String,
    pub group: String,
    pub name: String,
    /// Auto Build gives it album designs throughout; other events get them in turns with plain
    /// layouts.
    #[serde(default)]
    pub creative: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct StyleFamily {
    pub id: String,
    pub name: String,
    /// One line on how it looks.
    pub look: String,
}

/// Both lists, for the New album wizard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct AlbumCatalog {
    pub events: Vec<EventType>,
    pub styles: Vec<StyleFamily>,
}

static EVENTS: LazyLock<Vec<EventType>> = LazyLock::new(|| {
    serde_json::from_str(EVENTS_JSON).expect("assets/events.json is valid (tested)")
});
static STYLES: LazyLock<Vec<StyleFamily>> = LazyLock::new(|| {
    serde_json::from_str(STYLES_JSON).expect("assets/styles.json is valid (tested)")
});

pub fn events() -> &'static [EventType] {
    &EVENTS
}

pub fn styles() -> &'static [StyleFamily] {
    &STYLES
}

pub fn catalog() -> AlbumCatalog {
    AlbumCatalog {
        events: events().to_vec(),
        styles: styles().to_vec(),
    }
}

/// Whether albums of this event are built with album designs throughout (see `EventType`).
pub fn event_is_creative(id: &str) -> bool {
    events().iter().any(|e| e.id == id && e.creative)
}

/// The event's name, or the id itself when it is not in the list.
pub fn event_name(id: &str) -> &str {
    events()
        .iter()
        .find(|e| e.id == id)
        .map_or(id, |e| e.name.as_str())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn lists_load_with_unique_ids() {
        assert!(events().len() >= 30);
        assert_eq!(styles().len(), 12);
        let ids: HashSet<_> = events().iter().map(|e| &e.id).collect();
        assert_eq!(ids.len(), events().len(), "event ids are unique");
        let ids: HashSet<_> = styles().iter().map(|s| &s.id).collect();
        assert_eq!(ids.len(), styles().len(), "style ids are unique");
        assert!(events().iter().any(|e| e.id == OTHER_EVENT));
    }

    #[test]
    fn names_events() {
        assert_eq!(event_name("wedding-kerala"), "Hindu wedding, Kerala");
        assert_eq!(event_name("made-up"), "made-up");
    }
}
