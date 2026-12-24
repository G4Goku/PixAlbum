//! Blueprints: how an event's album usually runs, read from `assets/blueprints/*.json`. In this
//! version they give Auto Build chapter titles in order, a spread range per chapter, the title
//! spread's text and the default pacing. Matching moments to chapters needs Step 8's image model;
//! until then chapters come from time gaps alone.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::chapters::ChapterPlan;
use crate::style::Density;

const FILES: [&str; 4] = [
    include_str!("../../../assets/blueprints/kerala-hindu-wedding.json"),
    include_str!("../../../assets/blueprints/north-indian-wedding.json"),
    include_str!("../../../assets/blueprints/christian-wedding.json"),
    include_str!("../../../assets/blueprints/kids-birthday.json"),
];

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Blueprint {
    pub id: String,
    pub name: String,
    /// Event types (`assets/events.json`) it is the default for.
    pub events: Vec<String>,
    pub pacing: Density,
    pub title: BlueprintTitle,
    pub chapters: Vec<BlueprintChapter>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BlueprintTitle {
    /// With `{key}` for each field, e.g. `{bride} & {groom}`.
    pub text: String,
    pub fields: Vec<TitleField>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TitleField {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BlueprintChapter {
    pub title: String,
    /// The fewest and most spreads it usually takes.
    pub spreads: (usize, usize),
}

static BLUEPRINTS: LazyLock<Vec<Blueprint>> = LazyLock::new(|| {
    FILES
        .iter()
        .map(|json| serde_json::from_str(json).expect("assets/blueprints are valid (tested)"))
        .collect()
});

pub fn blueprints() -> &'static [Blueprint] {
    &BLUEPRINTS
}

pub fn blueprint(id: &str) -> Option<&'static Blueprint> {
    blueprints().iter().find(|b| b.id == id)
}

/// The blueprint an album of this event starts with, if one lists it.
pub fn for_event(event: &str) -> Option<&'static Blueprint> {
    blueprints()
        .iter()
        .find(|b| b.events.iter().any(|e| e == event))
}

impl Blueprint {
    /// Its chapters as Auto Build takes them.
    pub fn chapter_plans(&self) -> Vec<ChapterPlan> {
        self.chapters
            .iter()
            .map(|c| ChapterPlan {
                name: c.title.clone(),
                spreads: Some(c.spreads),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use album_doc::events;

    use super::*;

    #[test]
    fn blueprints_load_and_hold_together() {
        assert_eq!(blueprints().len(), FILES.len());
        let ids: HashSet<_> = blueprints().iter().map(|b| &b.id).collect();
        assert_eq!(ids.len(), blueprints().len(), "ids are unique");
        for b in blueprints() {
            assert!(!b.chapters.is_empty(), "{} has chapters", b.id);
            for e in &b.events {
                assert!(
                    events().iter().any(|x| &x.id == e),
                    "{}: no event {e}",
                    b.id
                );
            }
            for c in &b.chapters {
                let (lo, hi) = c.spreads;
                assert!(
                    lo >= 1 && lo <= hi,
                    "{}: {} spreads {lo}..{hi}",
                    b.id,
                    c.title
                );
            }
            let keys: Vec<&str> = b.title.fields.iter().map(|f| f.key.as_str()).collect();
            let mut rest = b.title.text.as_str();
            while let Some(open) = rest.find('{') {
                let close = rest[open..].find('}').expect("braces close") + open;
                let key = &rest[open + 1..close];
                assert!(keys.contains(&key), "{}: title uses {{{key}}}", b.id);
                rest = &rest[close + 1..];
            }
        }
    }

    #[test]
    fn events_find_their_blueprint() {
        assert_eq!(
            for_event("wedding-kerala").unwrap().id,
            "kerala-hindu-wedding"
        );
        assert_eq!(for_event("birthday").unwrap().id, "kids-birthday");
        assert!(for_event("conference").is_none());
        let plans = blueprint("christian-wedding").unwrap().chapter_plans();
        assert_eq!(plans[0].name, "Getting ready");
        assert_eq!(plans[0].spreads, Some((2, 4)));
    }
}
