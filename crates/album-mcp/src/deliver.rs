//! `deliver`: preflight or export an album with its saved export settings, make a client proof,
//! or read the comments a client saved from one. The app does the work; this picks the album and
//! the spreads and writes the short answer.

use rmcp::schemars;
use serde::Deserialize;

use crate::albums::{parse_range, pick, range_text};
use crate::host::{Finding, Host};
use crate::text::photo_id;

/// Problem rows shown before "and N more".
const MAX_ROWS: usize = 30;
/// Warnings named after an export starts.
const MAX_NAMED: usize = 5;

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct DeliverArgs {
    /// preflight (default), export, proof or comments.
    pub action: Option<String>,
    /// Album id or name; default: the open or only album.
    pub album: Option<String>,
    /// Spreads, e.g. 1-10,12; default: all.
    pub range: Option<String>,
    /// Export folder; for comments, the client's file.
    pub dest: Option<String>,
}

pub(crate) fn deliver(host: &dyn Host, args: DeliverArgs) -> Result<String, String> {
    let export = match args.action.as_deref().map(str::trim) {
        None | Some("" | "preflight") => false,
        Some("export") => true,
        Some("proof") => return proof(host, &args),
        Some("comments") => return comments(host, &args),
        Some(other) => {
            return Err(format!(
                "action is preflight, export, proof or comments, not {other:?}."
            ));
        }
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

/// Starts the album's next client proof: every spread, low resolution, watermarked.
fn proof(host: &dyn Host, args: &DeliverArgs) -> Result<String, String> {
    if args.range.as_deref().is_some_and(|r| !r.trim().is_empty())
        || args.dest.as_deref().is_some_and(|d| !d.trim().is_empty())
    {
        return Err(
            "A proof holds the whole album beside its exports: leave out range and dest.".into(),
        );
    }
    let albums = host.albums()?;
    let album = pick(&albums, args.album.as_deref())?;
    let started = host.proof(&album.id)?;
    Ok(format!(
        "album {} {}\nProof {} started: job {} to {}\nFollow it with status wait_s=20.",
        album.id, album.name, started.round, started.job, started.folder
    ))
}

/// Imports the comments file a client saved from a proof.
fn comments(host: &dyn Host, args: &DeliverArgs) -> Result<String, String> {
    if args.range.as_deref().is_some_and(|r| !r.trim().is_empty()) {
        return Err("Comments cover the whole album: leave out range.".into());
    }
    let Some(file) = args
        .dest
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
    else {
        return Err("Give the client's comments file as dest.".into());
    };
    let albums = host.albums()?;
    let album = pick(&albums, args.album.as_deref())?;
    let summary = host.import_comments(&album.id, file)?;
    Ok(format!(
        "album {} {}\nImported {summary}. view lists the open ones.",
        album.id, album.name
    ))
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
