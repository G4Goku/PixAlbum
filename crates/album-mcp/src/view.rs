//! `view`: an album as a text outline, a few words a spread, or as a contact sheet Claude can
//! look at: one JPEG of the spreads (or of photos matching a filter), each photo tagged with its
//! id, plus a one-line legend; or the layouts one spread could take. It only reads: the album
//! stays as it is, and the app does not switch to it.

use album_catalog::{Catalog, PhotoSort, fingerprints, list_photos};
use album_library::expand_shortlist;
use rmcp::schemars;
use serde::Deserialize;

use crate::albums::{parse_numbers, parse_range, pick, range_text};
use crate::host::{Host, Sheet, SheetOf};
use crate::notes::client_text;
use crate::outline::outline;
use crate::view_check::check;
use crate::view_designs::designs;
use crate::view_layouts::layouts;

const DEFAULT_WIDTH: u32 = 1024;

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct ViewArgs {
    /// Id or name; default: the open or only one.
    pub album: Option<String>,
    /// Spreads, e.g. 1-8 (with where: photo numbers); default: all.
    pub spreads: Option<String>,
    /// outline (default), check, sheet (image), overview (small), layouts or designs [idea].
    pub mode: Option<String>,
    /// Photo filter: a sheet of those instead.
    #[serde(rename = "where")]
    pub filter: Option<String>,
    /// 1024 (max 1568).
    pub width: Option<u32>,
}

/// What `view` shows.
#[derive(Debug, PartialEq)]
pub(crate) enum Viewed {
    Outline(String),
    Sheet { jpeg: Vec<u8>, legend: String },
}

impl ViewArgs {
    /// Whether `view` reads the open project's catalog for this.
    pub(crate) fn needs_catalog(&self) -> bool {
        let mode = self.mode.as_deref().map(str::trim).unwrap_or_default();
        self.filter.is_some() || matches!(mode, "layouts" | "check") || mode.starts_with("designs")
    }
}

/// `catalog` is the open project's, needed only when [`ViewArgs::needs_catalog`] says so.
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
        Some("overview") => Mode::Overview,
        Some("layouts") => Mode::Layouts,
        Some("check") => Mode::Check,
        Some(other) => match other.strip_prefix("designs") {
            Some(ideas) if ideas.is_empty() || ideas.starts_with(' ') => Mode::Designs(ideas),
            _ => {
                return Err(format!(
                    "mode is outline, check, sheet, overview, layouts or designs, not {other:?}."
                ));
            }
        },
    };
    let albums = host.albums()?;
    let brief = pick(&albums, args.album.as_deref())?;
    let album = host.album(&brief.id)?;
    let total = album.spreads.len() as u32;
    let mut numbers = parse_range(args.spreads.as_deref(), total)?;
    match mode {
        Mode::Outline => {
            let mut text = outline(&album, &numbers);
            text.push_str(&client_text(&host.client(&album.id), &numbers));
            return Ok(Viewed::Outline(text));
        }
        Mode::Check => {
            let catalog = catalog.ok_or("No project open: open one in PixAlbum first.")?;
            return check(&album, catalog, &numbers).map(Viewed::Outline);
        }
        Mode::Layouts | Mode::Designs(_) => {
            let [number] = numbers[..] else {
                let mode = match mode {
                    Mode::Layouts => "layouts",
                    _ => "designs",
                };
                return Err(format!("mode={mode} is for one spread: spreads=3."));
            };
            let catalog = catalog.ok_or("No project open: open one in PixAlbum first.")?;
            let text = match mode {
                Mode::Designs(ideas) => designs(&album, catalog, number, ideas)?,
                _ => layouts(&album, catalog, number, &host.saved_layouts())?,
            };
            return Ok(Viewed::Outline(text));
        }
        Mode::Sheet | Mode::Overview => {}
    }
    if numbers.is_empty() {
        numbers = (1..=total).collect();
    }
    let name = album.name.clone();
    let spreads = numbers.iter().map(|&n| n as usize - 1).collect();
    let album = Box::new(album);
    let overview = matches!(mode, Mode::Overview);
    // Preflight warns below 2/3 of the DPI; the sheet tags those red.
    let soft_ppi = album.preset.dpi * 2 / 3;
    let of = SheetOf::Spreads {
        album,
        spreads,
        overview,
    };
    let drawn = host.sheet(&of, width)?;
    let mut tags = match overview {
        true => "overview, numbers only".to_owned(),
        false => "tags: pN photo, tN text box, empty frame".to_owned(),
    };
    if drawn.soft > 0 {
        tags.push_str(&format!(
            " · {} red: under {soft_ppi} PPI, as preflight warns",
            drawn.soft
        ));
    }
    let legend = legend(
        &format!("{name} spreads"),
        &format!("of {total}"),
        &numbers,
        &drawn,
        &tags,
    );
    Ok(Viewed::Sheet {
        jpeg: drawn.jpeg,
        legend,
    })
}

enum Mode<'a> {
    Outline,
    Check,
    Sheet,
    Overview,
    Layouts,
    /// With the ideas asked for.
    Designs(&'a str),
}

fn photos(
    host: &dyn Host,
    catalog: &Catalog,
    filter: &str,
    range: Option<&str>,
    width: u32,
) -> Result<Viewed, String> {
    let wanted = expand_shortlist(catalog, filter).map_err(|e| e.to_string())?;
    let ids = list_photos(catalog.conn(), &wanted, PhotoSort::Time, false)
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
        "tags are photo ids",
    );
    Ok(Viewed::Sheet {
        jpeg: drawn.jpeg,
        legend,
    })
}

/// "Wedding spreads 1-8 of 16 · 1024×1100 px · tags are photo ids · more: spreads=9-16".
fn legend(what: &str, of: &str, numbers: &[u32], drawn: &Sheet, tags: &str) -> String {
    let shown = drawn.shown.min(numbers.len());
    let mut text = format!(
        "{what} {} {of} · {}×{} px · {tags}",
        range_text(&numbers[..shown]),
        drawn.width,
        drawn.height,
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
