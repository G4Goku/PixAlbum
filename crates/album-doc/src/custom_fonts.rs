//! The user's own fonts: files in the app's `fonts/` folder (for every project) and copies in a
//! project's `fonts/` folder of those its albums use, so the project draws the same on another
//! computer. `CustomFonts` joins them with the bundled ones; a project's copy goes first.
//!
//! A stored file is `<name>-<hash of its bytes>.ttf` (or `.otf`), its id everywhere: a changed
//! font is another id, so nothing drawn with the old one is taken for it.

use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::path::{Path, PathBuf};

use serde::Serialize;
use specta::Type;

use crate::atomic::write_atomic;
use crate::fonts::{FontCatalog, FontFamily, OWN_GROUP, fonts};
use crate::model::{Album, Element};
use crate::sfnt::{BOLD, BOLD_ITALIC, ITALIC, REGULAR, read_font};

/// The folder of own fonts, in the app's config folder and in a project bundle.
pub const FONTS_DIR: &str = "fonts";

/// One of the user's own families, as the editor lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FontEntry {
    pub family: String,
    /// Style key (`400`, `400i`, `700`, `700i`) → file id. There is always a `400`.
    pub files: BTreeMap<String, String>,
    /// In the app's list, for every project (else only this project has it).
    pub in_app: bool,
}

/// The fonts text can use: the bundled ones, and the user's own.
#[derive(Debug, Clone)]
pub struct CustomFonts {
    catalog: FontCatalog,
    paths: BTreeMap<String, PathBuf>,
    in_app: HashSet<String>,
}

impl Default for CustomFonts {
    fn default() -> Self {
        Self::bundled()
    }
}

/// A folder's families: name → style key → file.
type Families = BTreeMap<String, BTreeMap<String, PathBuf>>;

impl CustomFonts {
    /// The bundled fonts only.
    pub fn bundled() -> Self {
        Self {
            catalog: fonts().clone(),
            paths: BTreeMap::new(),
            in_app: HashSet::new(),
        }
    }

    /// The bundled fonts, those in the project bundle at `project` and those in the app's
    /// `app_dir`. Missing folders are fine; files that are not fonts are left out.
    pub fn load(project: Option<&Path>, app_dir: &Path) -> Self {
        let mut out = Self::bundled();
        let app = families_in(app_dir);
        out.in_app = app.keys().cloned().collect();
        let mut own = app;
        if let Some(root) = project {
            for (name, files) in families_in(&root.join(FONTS_DIR)) {
                own.entry(name).or_default().extend(files);
            }
        }
        let mut names: Vec<String> = own.keys().cloned().collect();
        names.sort_by_key(|n| n.to_lowercase());
        for name in names {
            let mut files = BTreeMap::new();
            for (key, path) in &own[&name] {
                let Some(id) = path.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                files.insert(key.clone(), id.to_owned());
                out.paths.insert(id.to_owned(), path.clone());
            }
            // The nearest style of a family without a plain one is its plain one.
            let nearest = [REGULAR, BOLD, ITALIC, BOLD_ITALIC]
                .iter()
                .find_map(|k| files.remove(*k));
            let Some(nearest) = nearest else { continue };
            files.insert(REGULAR.into(), nearest);
            out.catalog.families.push(FontFamily {
                sample: name.clone(),
                family: name,
                group: OWN_GROUP.into(),
                ranges: Vec::new(),
                files,
            });
        }
        out
    }

    /// The families text can name, the bundled ones first.
    pub fn catalog(&self) -> &FontCatalog {
        &self.catalog
    }

    /// Whether text in `family` draws in it (else it draws in the default font).
    pub fn has(&self, family: &str) -> bool {
        self.catalog.family(family).is_some()
    }

    /// The file with `id`, one of the user's own.
    pub fn path(&self, id: &str) -> Option<&Path> {
        self.paths.get(id).map(PathBuf::as_path)
    }

    /// The user's own families, by name.
    pub fn own(&self) -> impl Iterator<Item = &FontFamily> {
        self.catalog.families.iter().filter(|f| f.is_own())
    }

    /// The user's own families as the editor lists them.
    pub fn entries(&self) -> Vec<FontEntry> {
        self.own()
            .map(|f| FontEntry {
                family: f.family.clone(),
                files: f.files.clone(),
                in_app: self.in_app.contains(&f.family),
            })
            .collect()
    }

    /// These fonts without the own ones `album` does not use, so drawing it loads no others.
    pub fn for_album(mut self, album: &Album) -> Self {
        let used = album.font_names();
        self.catalog
            .families
            .retain(|f| !f.is_own() || used.contains(f.family.as_str()));
        let ids: HashSet<&String> = self
            .catalog
            .families
            .iter()
            .flat_map(|f| f.files.values())
            .collect();
        self.paths.retain(|id, _| ids.contains(id));
        self
    }
}

impl Album {
    /// Every font its text boxes name, the cover's too.
    pub fn font_names(&self) -> HashSet<&str> {
        let cover = self.cover.iter().flat_map(|c| &c.spread.elements);
        self.spreads
            .iter()
            .flat_map(|s| &s.elements)
            .chain(cover)
            .filter_map(|e| match e {
                Element::Text(t) => Some(t.font.as_str()),
                _ => None,
            })
            .collect()
    }
}

/// Copies the own fonts `album` uses from the app's `app_dir` into the project at `root`: the
/// styles it does not have yet. One that cannot be copied is only logged: the app's is used.
pub fn keep_used_fonts(root: &Path, app_dir: &Path, album: &Album) {
    let names: Vec<&str> = album
        .font_names()
        .into_iter()
        .filter(|n| fonts().family(n).is_none())
        .collect();
    if names.is_empty() {
        return;
    }
    let dir = root.join(FONTS_DIR);
    let (kept, app) = (families_in(&dir), families_in(app_dir));
    for name in names {
        for (key, path) in app.get(name).into_iter().flatten() {
            if kept.get(name).is_some_and(|files| files.contains_key(key)) {
                continue;
            }
            let copied = std::fs::read(path).and_then(|bytes| {
                write_atomic(&dir.join(path.file_name().unwrap_or_default()), &bytes)
            });
            if let Err(err) = copied {
                tracing::warn!(font = name, %err, "could not copy a font into the project");
            }
        }
    }
}

/// The fonts in `dir`, by the names inside the files. Of two files for one style the last by
/// name is used, so the choice never changes.
pub(crate) fn families_in(dir: &Path) -> Families {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(is_font_id)
        })
        .collect();
    paths.sort();
    let mut out = Families::new();
    for path in paths {
        let Ok(mut file) = File::open(&path) else {
            continue;
        };
        if let Ok(info) = read_font(&mut file)
            && fonts().family(&info.family).is_none()
        {
            out.entry(info.family)
                .or_default()
                .insert(info.key.to_owned(), path);
        }
    }
    out
}

/// Whether `id` can name a stored font file: `[a-z0-9-]`, then `.ttf` or `.otf`. Nothing else
/// (no folder, no other file) can be asked for by it.
pub fn is_font_id(id: &str) -> bool {
    let stem = id.strip_suffix(".ttf").or_else(|| id.strip_suffix(".otf"));
    stem.is_some_and(|s| {
        !s.is_empty()
            && s.len() <= 96
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    })
}

#[cfg(test)]
#[path = "custom_fonts_tests.rs"]
mod tests;
