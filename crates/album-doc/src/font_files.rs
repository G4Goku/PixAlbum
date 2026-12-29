//! Adding and removing the user's own fonts. A chosen file is only read: a copy goes into the
//! app's `fonts/` folder.

use std::io::Cursor;
use std::path::Path;

use crate::atomic::write_atomic;
use crate::custom_fonts::{FONTS_DIR, families_in};
use crate::error::{DocError, Result};
use crate::fonts::fonts;
use crate::looks::slug_id;
use crate::sfnt::{BOLD, BOLD_ITALIC, ITALIC, read_font};
use crate::store::AlbumStore;

/// The largest font file added.
pub const MAX_FONT_BYTES: u64 = 30 * 1024 * 1024;

/// A font file just added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddedFont {
    pub family: String,
    /// A variable font: only its default weight is drawn.
    pub variable: bool,
}

/// Copies the font file at `file` into the app's `dir`. The same style of the same family,
/// added before, is replaced. `opens` tells whether the renderer can read the bytes.
pub fn add_font(dir: &Path, file: &Path, opens: impl Fn(&[u8]) -> bool) -> Result<AddedFont> {
    let extension = file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_lowercase();
    if !matches!(extension.as_str(), "ttf" | "otf" | "ttc" | "woff" | "woff2") {
        return Err(invalid("only .ttf and .otf files can be added"));
    }
    let size = std::fs::metadata(file)?.len();
    if size > MAX_FONT_BYTES {
        return Err(invalid(format!(
            "it is {} MB; fonts up to {} MB can be added",
            size.div_ceil(1024 * 1024),
            MAX_FONT_BYTES / (1024 * 1024)
        )));
    }
    let bytes = std::fs::read(file)?;
    let info = read_font(&mut Cursor::new(&bytes)).map_err(invalid)?;
    if fonts().family(&info.family).is_some() {
        return Err(invalid(format!("PixAlbum already has {}", info.family)));
    }
    if !opens(&bytes) {
        return Err(invalid("the file is damaged or is not a font"));
    }
    let style = match info.key {
        BOLD => " bold",
        ITALIC => " italic",
        BOLD_ITALIC => " bold italic",
        _ => "",
    };
    // `slug_id` names what it cannot spell (a name in Malayalam letters) "look".
    let slug = match slug_id(&format!("{}{style}", info.family), |_| false) {
        s if s == "look" => "font".into(),
        s => s,
    };
    let kind = if bytes.starts_with(b"OTTO") {
        "otf"
    } else {
        "ttf"
    };
    let path = dir.join(format!("{slug}-{:016x}.{kind}", fnv1a(&bytes)));
    let old = families_in(dir)
        .remove(&info.family)
        .and_then(|mut files| files.remove(info.key));
    if !path.is_file() {
        write_atomic(&path, &bytes)?;
    }
    if let Some(old) = old.filter(|o| *o != path) {
        std::fs::remove_file(old)?;
    }
    Ok(AddedFont {
        family: info.family,
        variable: info.variable,
    })
}

/// Takes `family` out of the app's `dir`, and out of the project at `project` when none of its
/// albums (or their saved versions) use it. Returns the albums that do: they keep their copy.
/// `open` names the fonts of the album being edited, whose last changes may not be saved yet.
pub fn remove_font(
    dir: &Path,
    project: Option<&Path>,
    family: &str,
    open: Option<&crate::model::Album>,
) -> Result<Vec<String>> {
    let app = families_in(dir).remove(family);
    let kept = project.and_then(|root| families_in(&root.join(FONTS_DIR)).remove(family));
    if app.is_none() && kept.is_none() {
        return Err(DocError::NotFound(format!(
            "There is no added font {family:?}."
        )));
    }
    let uses = match project {
        Some(root) => font_uses(root, family, open)?,
        None => Vec::new(),
    };
    if let (Some(root), Some(album)) = (project, open) {
        crate::custom_fonts::keep_used_fonts(root, dir, album);
    }
    let mut gone: Vec<_> = app.into_iter().flatten().collect();
    if uses.is_empty() {
        gone.extend(kept.into_iter().flatten());
    }
    for (_, path) in gone {
        std::fs::remove_file(path)?;
    }
    Ok(uses)
}

/// The names of the project's albums that use `family`, now or in a saved version.
fn font_uses(root: &Path, family: &str, open: Option<&crate::model::Album>) -> Result<Vec<String>> {
    let store = AlbumStore::new(root);
    let mut uses = Vec::new();
    for summary in store.list()? {
        let now = open.filter(|a| a.id == summary.id);
        let used = now.is_some_and(|a| a.font_names().contains(family))
            || (now.is_none()
                && store
                    .read_saved(&summary.id)
                    .is_ok_and(|a| a.font_names().contains(family)))
            || store.versions(&summary.id)?.iter().any(|v| {
                store
                    .version_album(&summary.id, &v.file)
                    .is_ok_and(|a| a.font_names().contains(family))
            });
        if used {
            uses.push(summary.name);
        }
    }
    Ok(uses)
}

/// FNV-1a: names a file by its content, against mix-ups (not against forgery).
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn invalid(message: impl Into<String>) -> DocError {
    DocError::Invalid(message.into())
}

#[cfg(test)]
#[path = "font_files_tests.rs"]
mod tests;
