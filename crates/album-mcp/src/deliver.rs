//! `deliver`: preflight or export an album with its saved export settings. The app checks and
//! exports; this picks the album and the spreads and writes the short answer.

use rmcp::schemars;
use serde::Deserialize;

use crate::host::{AlbumBrief, Finding, Host};
use crate::text::photo_id;

/// Problem rows shown before "and N more".
const MAX_ROWS: usize = 30;
/// Warnings named after an export starts.
const MAX_NAMED: usize = 5;

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct DeliverArgs {
    /// preflight (default) or export.
    pub action: Option<String>,
    /// Album id or name; default: the open or only album.
    pub album: Option<String>,
    /// Spreads, e.g. 1-10,12; default: all.
    pub range: Option<String>,
    /// Folder for an export; default: ~/PixAlbum Exports.
    pub dest: Option<String>,
}

pub(crate) fn deliver(host: &dyn Host, args: DeliverArgs) -> Result<String, String> {
    let export = match args.action.as_deref().map(str::trim) {
        None | Some("" | "preflight") => false,
        Some("export") => true,
        Some(other) => return Err(format!("action is preflight or export, not {other:?}.")),
    };
    let albums = host.albums()?;
    let album = pick(&albums, args.album.as_deref())?;
    let spreads = parse_range(args.range.as_deref(), album.spreads)?;
    let checked = host.preflight(&album.id, &spreads)?;
    let shown = if spreads.is_empty() {
        let s = if album.spreads == 1 { "" } else { "s" };
        format!("{} spread{s}", album.spreads)
    } else {
        let s = if spreads.len() == 1 { "" } else { "s" };
        format!("spread{s} {} of {}", range_text(&spreads), album.spreads)
    };
    let mut out = format!(
        "album {} {} · {shown} · {}\n",
        album.id, album.name, checked.settings
    );
    let errors = checked.findings.iter().filter(|f| f.error).count();
    if !export || errors > 0 {
        out.push_str(&findings(&checked.findings));
        if export {
            out.push_str("\nExport not started: fix the errors first.");
        }
        return Ok(out);
    }
    let dest = args
        .dest
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty());
    let started = host.export(&album.id, &spreads, dest)?;
    out.push_str(&format!(
        "Export started: job {} to {}",
        started.job, started.folder
    ));
    let warnings = &checked.findings;
    if !warnings.is_empty() {
        let named: Vec<String> = warnings.iter().take(MAX_NAMED).map(brief).collect();
        out.push_str(&format!(
            "\nwarnings {}: {}",
            warnings.len(),
            named.join("; ")
        ));
        if warnings.len() > MAX_NAMED {
            out.push_str("; …");
        }
    }
    out.push_str("\nFollow it with status wait_s=20.");
    Ok(out)
}

/// The album asked for, or the open one, or the only one.
fn pick<'a>(albums: &'a [AlbumBrief], wanted: Option<&str>) -> Result<&'a AlbumBrief, String> {
    if albums.is_empty() {
        return Err("No albums yet: make one on the Design page.".into());
    }
    let list = || {
        let mut names: Vec<String> = albums
            .iter()
            .take(10)
            .map(|a| format!("{} {} ({} spreads)", a.id, a.name, a.spreads))
            .collect();
        if albums.len() > 10 {
            names.push(format!("{} more", albums.len() - 10));
        }
        names.join(", ")
    };
    let Some(wanted) = wanted.map(str::trim).filter(|w| !w.is_empty()) else {
        return albums
            .iter()
            .find(|a| a.open)
            .or(if albums.len() == 1 {
                albums.first()
            } else {
                None
            })
            .ok_or_else(|| format!("Say which album: {}.", list()));
    };
    if let Some(album) = albums.iter().find(|a| a.id == wanted) {
        return Ok(album);
    }
    let key = wanted.to_lowercase();
    let named: Vec<&AlbumBrief> = albums
        .iter()
        .filter(|a| a.name.to_lowercase() == key)
        .collect();
    match named.as_slice() {
        [one] => Ok(one),
        [] => Err(format!("No album {wanted:?}. Albums: {}.", list())),
        _ => Err(format!(
            "{} albums are named {wanted:?}: give the id. Albums: {}.",
            named.len(),
            list()
        )),
    }
}

/// Spread numbers from `1-10,12` (sorted, once each); empty or `all` means all.
pub(crate) fn parse_range(text: Option<&str>, count: u32) -> Result<Vec<u32>, String> {
    let text = text.map(str::trim).unwrap_or_default();
    if text.is_empty() || text.eq_ignore_ascii_case("all") {
        return Ok(Vec::new());
    }
    let bad = || format!("Write range like 1-10,12, not {text:?}.");
    let number = |s: &str| -> Result<u32, String> {
        let n: u32 = s
            .trim()
            .trim_start_matches(['s', 'S'])
            .parse()
            .map_err(|_| bad())?;
        if n == 0 || n > count {
            return Err(format!("Spreads are 1 to {count}; {n} is not one."));
        }
        Ok(n)
    };
    let mut out = Vec::new();
    for part in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        match part.split_once('-') {
            Some((a, b)) => {
                let (a, b) = (number(a)?, number(b)?);
                if a > b {
                    return Err(bad());
                }
                out.extend(a..=b);
            }
            None => out.push(number(part)?),
        }
    }
    out.sort_unstable();
    out.dedup();
    if out.is_empty() {
        return Err(bad());
    }
    Ok(out)
}

/// `1-10,12` from sorted spread numbers.
fn range_text(numbers: &[u32]) -> String {
    let mut runs: Vec<(u32, u32)> = Vec::new();
    for &n in numbers {
        match runs.last_mut() {
            Some((_, end)) if *end + 1 == n => *end = n,
            _ => runs.push((n, n)),
        }
    }
    runs.iter()
        .map(|&(a, b)| {
            if a == b {
                a.to_string()
            } else {
                format!("{a}-{b}")
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The problems as a table, or that there are none.
fn findings(list: &[Finding]) -> String {
    if list.is_empty() {
        return "No problems found: ready to export.".into();
    }
    let errors = list.iter().filter(|f| f.error).count();
    let mut out = format!(
        "errors {errors} · warnings {}\nlevel|spread|photo|problem",
        list.len() - errors
    );
    for f in list.iter().take(MAX_ROWS) {
        out.push_str(&format!(
            "\n{}|{}|{}|{}",
            if f.error { "error" } else { "warn" },
            f.spread.map(spread_id).unwrap_or_default(),
            f.photo.map(photo_id).unwrap_or_default(),
            f.problem
        ));
    }
    if list.len() > MAX_ROWS {
        out.push_str(&format!("\nand {} more", list.len() - MAX_ROWS));
    }
    out
}

/// `s07 p0233 152 ppi < 300 dpi`.
fn brief(f: &Finding) -> String {
    let mut words: Vec<String> = Vec::new();
    words.extend(f.spread.map(spread_id));
    words.extend(f.photo.map(photo_id));
    words.push(f.problem.clone());
    words.join(" ")
}

fn spread_id(n: u32) -> String {
    format!("s{n:02}")
}

#[cfg(test)]
#[path = "deliver_tests.rs"]
mod tests;
