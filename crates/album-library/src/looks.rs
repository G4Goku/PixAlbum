//! A project's own looks: `.cube` files imported into its bundle's `looks/` folder, listed beside
//! the built-ins, and removed once no photo uses them. The chosen file is only read.

use std::path::Path;

use album_doc::{
    Album, AlbumStore, Element, LOOKS_DIR, LookEntry, Looks, cube_title, parse_cube, slug_id,
    write_atomic,
};

use crate::error::{LibraryError, Result};

/// The largest `.cube` file imported (a 64³ LUT is about 7 MB of text).
pub const MAX_LOOK_BYTES: u64 = 16 * 1024 * 1024;

/// The built-in looks and those in the project at `root`.
pub fn project_looks(root: &Path) -> Looks {
    Looks::load(&root.join(LOOKS_DIR))
}

/// Copies the `.cube` file at `file` into the project at `root`, under an id made from its file
/// name. A file without a `TITLE` gets one, so the project lists it by that name.
pub fn import_look(root: &Path, file: &Path) -> Result<LookEntry> {
    let size = std::fs::metadata(file)?.len();
    if size > MAX_LOOK_BYTES {
        return Err(invalid(format!(
            "The file is {} MB; looks up to {} MB are read.",
            size.div_ceil(1024 * 1024),
            MAX_LOOK_BYTES / (1024 * 1024)
        )));
    }
    let bytes = std::fs::read(file)?;
    let text = String::from_utf8(bytes)
        .map_err(|_| invalid("The file is not text: a .cube look is a text file."))?;
    parse_cube(&text).map_err(|e| invalid(format!("Cannot read the look: {e}")))?;
    let stem = file
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("look")
        .trim()
        .to_owned();
    let looks = project_looks(root);
    let id = slug_id(&stem, |id| looks.has(id));
    let (name, text) = match cube_title(&text) {
        Some(title) => (title, text),
        None => {
            let title = stem.replace('"', "'");
            (title.clone(), format!("TITLE \"{title}\"\n{text}"))
        }
    };
    let dir = root.join(LOOKS_DIR);
    std::fs::create_dir_all(&dir)?;
    write_atomic(&dir.join(format!("{id}.cube")), text.as_bytes())?;
    Ok(LookEntry {
        id,
        name,
        builtin: false,
    })
}

/// Photos that use look `id`, album by album: `(album name, photos)`. `open` stands in for its
/// saved copy (the album in the editor may hold changes not yet written).
pub fn look_uses(root: &Path, id: &str, open: Option<&Album>) -> Result<Vec<(String, usize)>> {
    let store = AlbumStore::new(root);
    let mut uses = Vec::new();
    for summary in store.list()? {
        let saved;
        let album = match open.filter(|a| a.id == summary.id) {
            Some(a) => a,
            None => match store.read_saved(&summary.id) {
                Ok(a) => {
                    saved = a;
                    &saved
                }
                Err(_) => continue,
            },
        };
        let n = album
            .spreads
            .iter()
            .flat_map(|s| &s.elements)
            .filter(|e| match e {
                Element::Photo(f) => f.adjust.as_ref().and_then(|a| a.look.as_deref()) == Some(id),
                _ => false,
            })
            .count();
        if n > 0 {
            uses.push((album.name.clone(), n));
        }
    }
    Ok(uses)
}

/// Removes project look `id`, unless photos still use it (`open` as for `look_uses`).
pub fn remove_look(root: &Path, id: &str, open: Option<&Album>) -> Result<()> {
    let looks = project_looks(root);
    let Some(entry) = looks.project_entries().into_iter().find(|e| e.id == id) else {
        return Err(LibraryError::NotFound(format!(
            "This project has no look {id:?}."
        )));
    };
    let uses = look_uses(root, id, open)?;
    if !uses.is_empty() {
        let total: usize = uses.iter().map(|(_, n)| n).sum();
        let s = if total == 1 { "" } else { "s" };
        let albums: Vec<&str> = uses.iter().map(|(name, _)| name.as_str()).collect();
        return Err(invalid(format!(
            "{} is on {total} photo{s} in {}. Take the look off them first.",
            entry.name,
            albums.join(", ")
        )));
    }
    std::fs::remove_file(root.join(LOOKS_DIR).join(format!("{id}.cube")))?;
    Ok(())
}

fn invalid(message: impl Into<String>) -> LibraryError {
    LibraryError::Invalid(message.into())
}

#[cfg(test)]
#[path = "looks_tests.rs"]
mod tests;
