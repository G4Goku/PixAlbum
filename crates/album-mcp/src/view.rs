//! `view`: an album as a text outline, a few words a spread, or as a contact sheet Claude can
//! look at: one JPEG of the spreads (or of photos matching a filter), each photo tagged with its
//! id, plus a one-line legend; or the layouts one spread could take. It only reads: the album
//! stays as it is, and the app does not switch to it.

use album_catalog::{Catalog, PhotoSort, fingerprints, list_photos};
use rmcp::schemars;
use serde::Deserialize;

use crate::albums::{parse_numbers, parse_range, pick, range_text};
use crate::host::{Host, Sheet, SheetOf};
use crate::outline::outline;
use crate::view_layouts::layouts;

const DEFAULT_WIDTH: u32 = 1024;

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct ViewArgs {
    /// Album id or name; default: the open or only one.
    pub album: Option<String>,
    /// Spreads, e.g. 1-8 (with where: photo numbers); default: all.
    pub spreads: Option<String>,
    /// outline (default), sheet (an image) or layouts (one spread's choices).
    pub mode: Option<String>,
    /// Photo filter: a sheet of those photos instead.
    #[serde(rename = "where")]
    pub filter: Option<String>,
    /// Sheet width: 1024 (max 1568).
    pub width: Option<u32>,
}

/// What `view` shows.
#[derive(Debug, PartialEq)]
pub(crate) enum Viewed {
    Outline(String),
    Sheet { jpeg: Vec<u8>, legend: String },
}

/// `catalog` is the open project's, needed only with `where` and `mode=layouts`.
pub(crate) fn view(
    host: &dyn Host,
    catalog: Option<&Catalog>,
    args: ViewArgs,
) -> Result<Viewed, String> {
    let width = args.width.unwrap_or(DEFAULT_WIDTH);
    if let Some(filter) = args.filter.as_deref().filter(|f| !f.trim().is_empty()) {
        let catalog = catalog.ok_or("No project open: open one in PixAlbum first.")?;
        return photos(host, catalog, filter, args.spreads.as_deref(), width);
    }
    let mode = match args.mode.as_deref().map(str::trim) {
        None | Some("") | Some("outline") => Mode::Outline,
        Some("sheet") => Mode::Sheet,
        Some("layouts") => Mode::Layouts,
        Some(other) => {
            return Err(format!("mode is outline, sheet or layouts, not {other:?}."));
        }
    };
    let albums = host.albums()?;
    let brief = pick(&albums, args.album.as_deref())?;
    let album = host.album(&brief.id)?;
    let total = album.spreads.len() as u32;
    let mut numbers = parse_range(args.spreads.as_deref(), total)?;
    match mode {
        Mode::Outline => return Ok(Viewed::Outline(outline(&album, &numbers))),
        Mode::Layouts => {
            let [number] = numbers[..] else {
                return Err("mode=layouts is for one spread: spreads=3.".into());
            };
            let catalog = catalog.ok_or("No project open: open one in PixAlbum first.")?;
            let text = layouts(&album, catalog, number, &host.saved_layouts())?;
            return Ok(Viewed::Outline(text));
        }
        Mode::Sheet => {}
    }
    if numbers.is_empty() {
        numbers = (1..=total).collect();
    }
    let name = album.name.clone();
    let spreads = numbers.iter().map(|&n| n as usize - 1).collect();
    let album = Box::new(album);
    let drawn = host.sheet(&SheetOf::Spreads { album, spreads }, width)?;
    let legend = legend(
        &format!("{name} spreads"),
        &format!("of {total}"),
        &numbers,
        &drawn,
    );
    Ok(Viewed::Sheet {
        jpeg: drawn.jpeg,
        legend,
    })
}

enum Mode {
    Outline,
    Sheet,
    Layouts,
}

fn photos(
    host: &dyn Host,
    catalog: &Catalog,
    filter: &str,
    range: Option<&str>,
    width: u32,
) -> Result<Viewed, String> {
    let ids = list_photos(catalog.conn(), filter, PhotoSort::Time, false)
        .map_err(|e| e.to_string())?
        .ids;
    if ids.is_empty() {
        return Err(format!("No photos match {filter:?}."));
    }
    let total = ids.len() as u32;
    let mut numbers = parse_numbers(range, total, "Photos")?;
    if numbers.is_empty() {
        numbers = (1..=total).collect();
    }
    let chosen: Vec<u32> = numbers.iter().map(|&n| ids[n as usize - 1]).collect();
    let fps = fingerprints(catalog.conn(), &chosen).map_err(|e| e.to_string())?;
    let items = chosen
        .iter()
        .map(|id| (*id, fps.get(id).cloned().unwrap_or_default()))
        .collect();
    let drawn = host.sheet(&SheetOf::Photos(items), width)?;
    let legend = legend(
        "photos",
        &format!("of {total} where {filter}, by time"),
        &numbers,
        &drawn,
    );
    Ok(Viewed::Sheet {
        jpeg: drawn.jpeg,
        legend,
    })
}

/// "Wedding spreads 1-8 of 16 · 1024×1100 px · tags are photo ids · more: spreads=9-16".
fn legend(what: &str, of: &str, numbers: &[u32], drawn: &Sheet) -> String {
    let shown = drawn.shown.min(numbers.len());
    let mut text = format!(
        "{what} {} {of} · {}×{} px · tags are photo ids",
        range_text(&numbers[..shown]),
        drawn.width,
        drawn.height
    );
    if shown < numbers.len() {
        text.push_str(&format!(
            " · more: spreads={}",
            range_text(&numbers[shown..])
        ));
    }
    if drawn.missing > 0 {
        let n = drawn.missing;
        let s = if n == 1 { "" } else { "s" };
        text.push_str(&format!(
            " · {n} photo{s} without a preview yet, left blank: being made, view again shortly"
        ));
    }
    text
}

/// Standard base64 with padding (RFC 4648), for image content.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let at = |i: usize| u32::from(chunk.get(i).copied().unwrap_or(0));
        let n = (at(0) << 16) | (at(1) << 8) | at(2);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ABC[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
