//! The looks a project can use: the built-ins, then those imported into its bundle's `looks/`
//! folder (one `<id>.cube` each). Project files are read when first drawn, not when listed.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use serde::Serialize;
use specta::Type;

use crate::look::{Lut, builtin_looks, builtin_lut, check_look_id, parse_cube};

/// The bundle folder that holds a project's looks.
pub const LOOKS_DIR: &str = "looks";

/// A look as the editor lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LookEntry {
    pub id: String,
    pub name: String,
    /// Built in, or imported into this project.
    pub builtin: bool,
}

#[derive(Debug)]
struct ProjectLook {
    entry: LookEntry,
    path: PathBuf,
    lut: OnceLock<Option<Arc<Lut>>>,
}

/// The built-in looks and a project's own.
#[derive(Debug, Clone, Default)]
pub struct Looks {
    project: Vec<Arc<ProjectLook>>,
}

impl Looks {
    /// The built-in looks only.
    pub fn builtin() -> Self {
        Self::default()
    }

    /// The built-ins and the looks in `dir` (a bundle's `looks/`; missing is fine). Files whose
    /// name is not a look id, or that clash with a built-in, are left out.
    pub fn load(dir: &Path) -> Self {
        let mut project: Vec<Arc<ProjectLook>> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let path = e.path();
                let id = path
                    .file_name()?
                    .to_str()?
                    .strip_suffix(".cube")?
                    .to_owned();
                if check_look_id(&id).is_err() || builtin_lut(&id).is_some() {
                    return None;
                }
                let name = read_title(&path).unwrap_or_else(|| id.clone());
                Some(Arc::new(ProjectLook {
                    entry: LookEntry {
                        id,
                        name,
                        builtin: false,
                    },
                    path,
                    lut: OnceLock::new(),
                }))
            })
            .collect();
        project.sort_by(|a, b| {
            a.entry
                .name
                .to_lowercase()
                .cmp(&b.entry.name.to_lowercase())
        });
        Self { project }
    }

    /// The LUT of `id`, built-ins first; `None` when unknown or its file cannot be read.
    pub fn get(&self, id: &str) -> Option<Arc<Lut>> {
        builtin_lut(id).or_else(|| {
            let look = self.project.iter().find(|l| l.entry.id == id)?;
            look.lut
                .get_or_init(|| {
                    let text = std::fs::read_to_string(&look.path).ok()?;
                    parse_cube(&text).ok().map(Arc::new)
                })
                .clone()
        })
    }

    /// Whether `id` names a built-in or a project look.
    pub fn has(&self, id: &str) -> bool {
        builtin_lut(id).is_some() || self.project.iter().any(|l| l.entry.id == id)
    }

    /// Every look: the built-ins in their order, then the project's by name.
    pub fn entries(&self) -> Vec<LookEntry> {
        builtin_looks()
            .iter()
            .map(|l| LookEntry {
                id: l.id.clone(),
                name: l.name.clone(),
                builtin: true,
            })
            .chain(self.project.iter().map(|l| l.entry.clone()))
            .collect()
    }

    /// The project's own looks.
    pub fn project_entries(&self) -> Vec<LookEntry> {
        self.project.iter().map(|l| l.entry.clone()).collect()
    }

    /// Every id, as `entries` orders them.
    pub fn ids(&self) -> Vec<String> {
        self.entries().into_iter().map(|e| e.id).collect()
    }
}

/// A `.cube` file's `TITLE`, from the lines before its table.
pub fn cube_title(text: &str) -> Option<String> {
    title_in(text.lines().map(str::to_owned))
}

fn read_title(path: &Path) -> Option<String> {
    let file = std::fs::File::open(path).ok()?;
    title_in(
        BufReader::new(file)
            .lines()
            .map_while(std::result::Result::ok),
    )
}

fn title_in(lines: impl Iterator<Item = String>) -> Option<String> {
    for line in lines.take(200) {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("TITLE") {
            let title = rest.trim().trim_matches('"').trim();
            return (!title.is_empty()).then(|| title.to_owned());
        }
        if line.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '.') {
            return None;
        }
    }
    None
}

/// A look id from a name: lower case, other characters as dashes, then `-2`, `-3`, … while
/// `taken` says the id is in use.
pub fn slug_id(name: &str, taken: impl Fn(&str) -> bool) -> String {
    let mut slug = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            slug.push(c.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let mut base: String = slug.trim_end_matches('-').chars().take(56).collect();
    base = base.trim_end_matches('-').to_owned();
    if base.is_empty() {
        base = "look".into();
    }
    let mut id = base.clone();
    let mut n = 2;
    while taken(&id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

#[cfg(test)]
#[path = "looks_tests.rs"]
mod tests;
