//! The `pixalbum` skill for Claude Code (`skills/pixalbum/`) against the app: every filter, mode,
//! op, pattern and id it names is one the app takes, and each file stays within its size.

use std::collections::BTreeSet;
use std::path::PathBuf;

use album_doc::{builtin_presets, events};
use album_library::{designs, expand_shortlist, parse_op, styles_with_tokens};

use crate::fake::FakeHost;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../skills/pixalbum")
}

/// Every file of the skill by its name (`events/other.md`), with its text.
fn files() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for folder in ["", "events/"] {
        for entry in std::fs::read_dir(root().join(folder)).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            if name.ends_with(".md") {
                let text = std::fs::read_to_string(entry.path()).unwrap();
                out.push((format!("{folder}{name}"), text));
            }
        }
    }
    out
}

/// The parts of `text` between backticks.
fn code(text: &str) -> Vec<&str> {
    text.split('`').skip(1).step_by(2).collect()
}

/// The values given to `key` in the code of all files: `mode=check`, `where="id:p12"`.
fn values(key: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (_, text) in files() {
        for span in code(&text) {
            for (at, _) in span.match_indices(&format!("{key}=")) {
                let rest = &span[at + key.len() + 1..];
                let value = match rest.strip_prefix('"') {
                    Some(quoted) => quoted.split('"').next().unwrap(),
                    None => rest.split(' ').next().unwrap(),
                };
                out.insert(value.to_owned());
            }
        }
    }
    out
}

#[test]
fn each_file_stays_small() {
    for (name, text) in files() {
        let most = match name.as_str() {
            "SKILL.md" => 700,
            "cull.md" => 800,
            "design.md" => 1000,
            "patterns.md" => 1300,
            "check.md" => 500,
            _ => 450,
        };
        let size = text.chars().count().div_ceil(4);
        println!("{size:>5} / {most:<5} {name}");
        assert!(size <= most, "{name}: {size} tokens, at most {most}");
    }
}

#[test]
fn the_files_it_points_to_are_there() {
    let files = files();
    let has = |name: &str| files.iter().any(|(n, _)| n == name);
    for (name, text) in &files {
        for span in code(text).into_iter().filter(|s| s.ends_with(".md")) {
            assert!(has(span), "{name} points to {span}");
        }
    }
    let skill = &files.iter().find(|(n, _)| n == "SKILL.md").unwrap().1;
    let line = skill.lines().find(|l| l.starts_with("Event file")).unwrap();
    let named: Vec<&str> = code(line)
        .into_iter()
        .filter(|s| !s.ends_with('/'))
        .collect();
    for event in &named {
        assert!(has(&format!("events/{event}.md")), "no file for {event}");
    }
    let events = files.iter().filter(|(n, _)| n.starts_with("events/"));
    assert_eq!(
        events.count(),
        named.len(),
        "SKILL.md names every event file"
    );
}

#[test]
fn its_filters_and_modes_work() {
    let host = FakeHost::shoot(40);
    let catalog = album_catalog::Catalog::open(&host.project.as_ref().unwrap().catalog).unwrap();
    let filters = values("where");
    assert!(filters.len() >= 4, "{filters:?}");
    for filter in filters {
        // S stands for the number the skill works out.
        let filter = filter.replace("shortlist:S", "shortlist:20");
        let plain = expand_shortlist(&catalog, &filter).unwrap();
        album_catalog::parse_filter(&plain).unwrap_or_else(|e| panic!("{filter}: {e}"));
    }
    let modes = values("mode");
    for wanted in ["overview", "check", "sheet", "designs"] {
        assert!(modes.contains(wanted), "{wanted}: {modes:?}");
    }
    for mode in modes {
        let mode = mode.replace("<name>", "rise");
        let known = matches!(mode.as_str(), "overview" | "check" | "sheet" | "designs")
            || mode.strip_prefix("designs ").is_some_and(is_pattern);
        assert!(known, "mode {mode:?}");
    }
}

fn patterns() -> BTreeSet<&'static str> {
    designs()
        .iter()
        .flat_map(|d| d.patterns.iter().map(String::as_str))
        .collect()
}

fn is_pattern(name: &str) -> bool {
    patterns().contains(name)
}

#[test]
fn it_knows_every_pattern_and_no_other() {
    let text = std::fs::read_to_string(root().join("patterns.md")).unwrap();
    let named: BTreeSet<&str> = code(&text)
        .into_iter()
        // One letter names an album the designs come from.
        .filter(|s| s.len() > 1 && !s.contains([' ', '=']))
        .collect();
    assert_eq!(named, patterns());
}

#[test]
fn its_ops_are_ops() {
    let mut seen = 0;
    for (name, text) in files() {
        for span in code(&text) {
            let mut words = span.split(' ');
            let verb = words.next().unwrap();
            let target = words.next().unwrap_or_default();
            let op = ["photos", "layout", "swap", "crop", "hero"].contains(&verb)
                && target.starts_with(['s', 'p'])
                && target[1..].starts_with(|c: char| c.is_ascii_digit());
            if op {
                parse_op(span).unwrap_or_else(|e| panic!("{name}: {span}: {e}"));
                seen += 1;
            }
        }
    }
    assert!(seen >= 4, "{seen} ops");
}

#[test]
fn its_events_styles_and_sizes_exist() {
    let event = |id: &str| events().iter().any(|e| e.id == id);
    for id in values("event").iter().filter(|e| *e != "…") {
        assert!(event(id), "{id}");
    }
    for (name, text) in files().iter().filter(|(n, _)| n.starts_with("events/")) {
        for id in code(text).into_iter().filter(|s| !s.contains([' ', '='])) {
            assert!(event(id) || is_pattern(id), "{name}: {id}");
        }
        // "style fine-art or kids-playful."
        for (at, _) in text.match_indices(", style ") {
            let line = text[at + ", style ".len()..].lines().next().unwrap();
            let list = line.split(['.', ',']).next().unwrap();
            for id in list.split(" or ") {
                assert!(styles_with_tokens().any(|s| s == id), "{name}: {id}");
            }
        }
    }
    let design = std::fs::read_to_string(root().join("design.md")).unwrap();
    for id in code(&design)
        .into_iter()
        .filter(|s| s.starts_with("sheet-"))
    {
        assert!(builtin_presets().iter().any(|p| p.id == id), "{id}");
    }
    let styles = design.split("Styles: ").nth(1).unwrap();
    for part in styles.split('.').next().unwrap().split(", ") {
        let id = part.split(" for ").next().unwrap();
        assert!(styles_with_tokens().any(|s| s == id), "{id}");
    }
}
