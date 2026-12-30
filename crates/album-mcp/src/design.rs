//! `build` and `edit`: Auto Build a new album or rebuild one, and batched spread ops. The work
//! is `album-library`'s (`build_edit`, `design_edits`), done inside [`Host::change`], so each
//! call is one undo step in the app and shows there at once. This file picks the album, reads
//! the arguments and writes the short answer.

use album_catalog::Catalog;
use album_doc::{Album, Element, NewAlbum, events};
use album_library::{
    BuildRequest, BuildSummary, Choices, DesignChoice, DesignOp, Mix, OPS_HELP, PhotoChoice, TITLE,
    blueprint, blueprint_for_event, blueprints, build_edit, design_edits, parse_op, plan_build,
    styles_with_tokens,
};
use rmcp::schemars;
use serde::Deserialize;

use crate::albums::{pick, range_text};
use crate::host::{Change, Changed, Host};
use crate::outline::{header, line, outline};

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct BuildArgs {
    /// Album to rebuild; default: the open one.
    pub album: Option<String>,
    /// Or a new album's name (with preset, style, event).
    pub new: Option<String>,
    /// e.g. square-12, sheet-12x36.
    pub preset: Option<String>,
    /// e.g. royal-heritage, editorial.
    pub style: Option<String>,
    /// e.g. wedding-kerala; default other.
    pub event: Option<String>,
    /// auto (picks, else not_rejected), picks, not_rejected or a filter.
    pub photos: Option<String>,
    /// This many stars or more.
    pub stars: Option<u8>,
    /// airy, balanced or dense.
    pub pacing: Option<String>,
    /// In all, title included; default from pacing.
    pub spreads: Option<u32>,
    /// Blueprint id or none; default the event's.
    pub blueprint: Option<String>,
    /// Title spread; default: kept, else the album name; "" for none.
    pub title: Option<String>,
    /// Under the title; default: kept, else the first day.
    pub subtitle: Option<String>,
    pub seed: Option<u64>,
    /// auto (by event), creative, mixed or simple.
    pub designs: Option<String>,
    /// Designs with words too: only if the user asks.
    pub words: Option<bool>,
    /// true: rebuild over photos.
    pub confirm: Option<bool>,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
#[schemars(crate = "rmcp::schemars")]
pub(crate) struct EditArgs {
    /// Album id or name; default: the open one.
    pub album: Option<String>,
    /// Ops, e.g. ["swap p12 p40", "layout s3 next"]. Syntax: pixalbum://help/ops or ["help"].
    pub ops: Vec<String>,
    /// true: allows delete.
    pub confirm: Option<bool>,
}

pub(crate) fn build(host: &dyn Host, catalog: &Catalog, args: BuildArgs) -> Result<String, String> {
    let mut request = BuildRequest {
        photos: photo_choice(args.photos.as_deref())?,
        min_stars: args.stars.unwrap_or(0).min(5),
        density: args.pacing.as_deref().map(pacing).transpose()?,
        spreads: args.spreads,
        blueprint: None,
        title: String::new(),
        subtitle: String::new(),
        seed: args.seed.unwrap_or(1),
        designs: args
            .designs
            .as_deref()
            .map_or(Ok(DesignChoice::Auto), designs)?,
        words: args.words == Some(true),
    };
    let (id, made) = match args.new.as_deref().map(str::trim) {
        Some(name) if !name.is_empty() => {
            if args.album.is_some() {
                return Err("Give album (to rebuild) or new (a name), not both.".into());
            }
            let spec = new_album(host, name, &args)?;
            // Checked on a stand-in first, so a build that cannot work makes no album.
            let preview =
                Album::new("preview".into(), spec.clone(), 0.0).map_err(|e| e.to_string())?;
            fill(&mut request, &preview, catalog, &args)?;
            plan_build(catalog, &preview, &request).map_err(|e| e.to_string())?;
            (host.create(spec)?, true)
        }
        _ => {
            let albums = host.albums()?;
            if albums.is_empty() {
                return Err(
                    "No albums yet: make one with new=\"Name\", preset, style and event.".into(),
                );
            }
            (pick(&albums, args.album.as_deref())?.id.clone(), false)
        }
    };
    let confirm = args.confirm == Some(true);
    let mut summary: Option<BuildSummary> = None;
    let colors = host.colors();
    let changed = host.change(&id, &mut |album, catalog, _| {
        if !made {
            fill(&mut request, album, catalog, &args)?;
            if has_photos(album) && !confirm {
                return Err(format!(
                    "Album {} has photos on its {} spreads: rebuilding replaces them all. Send \
                     confirm=true to go ahead (undo brings them back).",
                    album.name,
                    album.spreads.len()
                ));
            }
        }
        let (edit, label, s) =
            build_edit(catalog, album, &request, Some(&colors)).map_err(|e| e.to_string())?;
        summary = Some(s);
        Ok(Change {
            edits: vec![edit],
            label,
        })
    })?;
    let mut out = outline(&changed.album, &[]);
    if let Some(s) = summary {
        out.push_str(&notes(&s));
    }
    out.push_str(&said(&changed, made));
    Ok(out)
}

/// What a failed op is sent back with: the help lines of its verb (and how spreads and photos are
/// named), or the whole help when the verb is not one there is.
fn help_for(text: &str) -> String {
    let verb = text
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let lines: Vec<&str> = OPS_HELP
        .lines()
        .filter(|l| l.split_whitespace().next() == Some(verb.as_str()))
        .collect();
    let names = OPS_HELP.lines().find(|l| l.starts_with("sN ="));
    match names {
        Some(names) if !lines.is_empty() => format!("{names}\n{}", lines.join("\n")),
        _ => OPS_HELP.into(),
    }
}

pub(crate) fn edit(host: &dyn Host, args: EditArgs) -> Result<String, String> {
    let lines: Vec<&str> = args
        .ops
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if lines.is_empty() {
        return Err(format!("Give at least one op.\n{OPS_HELP}"));
    }
    let mut ops = Vec::new();
    for (i, text) in lines.iter().enumerate() {
        let op = parse_op(text)
            .map_err(|e| format!("op {} {text:?}: {e}\n{}", i + 1, help_for(text)))?;
        ops.push(op);
    }
    if ops.iter().any(DesignOp::alone) && ops.len() > 1 {
        return Err("undo, redo and help go alone in a call.".into());
    }
    if ops[0] == DesignOp::Help {
        return Ok(OPS_HELP.into());
    }
    let id = pick(&host.albums()?, args.album.as_deref())?.id.clone();
    if matches!(ops[0], DesignOp::Undo | DesignOp::Redo) {
        let changed = host.undo_album(&id, ops[0] == DesignOp::Redo)?;
        let mut out = changed
            .message
            .clone()
            .unwrap_or_else(|| format!("Nothing to {}.", lines[0].to_lowercase()));
        out.push('\n');
        out.push_str(&header(&changed.album));
        out.push_str(&opened(&changed));
        return Ok(out);
    }
    let confirm = args.confirm == Some(true);
    let mut failed = None;
    let mut touched = Vec::new();
    let (looks, fonts, colors) = (host.looks(), host.fonts(), host.colors());
    let result = host.change(&id, &mut |album, catalog, saved| match design_edits(
        catalog,
        album,
        &Choices {
            saved,
            looks: &looks,
            fonts: &fonts,
            colors: &colors,
        },
        &ops,
        confirm,
    ) {
        Ok(designed) => {
            touched = designed.spreads.clone();
            Ok(Change {
                edits: designed.edits,
                label: designed.label,
            })
        }
        Err(f) => {
            failed = Some(f.index);
            Err(f.error.to_string())
        }
    });
    let changed = result.map_err(|e| match failed {
        Some(i) => format!("op {} {:?}: {e} Nothing changed.", i + 1, lines[i]),
        None => e,
    })?;
    let mut out = changed
        .message
        .clone()
        .unwrap_or_else(|| "Nothing changed.".into());
    let numbers: Vec<u32> = touched
        .iter()
        .filter_map(|id| changed.album.spread_index(*id))
        .map(|i| i as u32 + 1)
        .collect();
    for &n in numbers.iter().take(SHOWN) {
        out.push('\n');
        out.push_str(&line(&changed.album, n));
    }
    if numbers.len() > SHOWN {
        let rest = range_text(&numbers[SHOWN..]);
        out.push_str(&format!(
            "\nand spreads {rest}: view spreads={rest} shows them"
        ));
    }
    out.push_str(&opened(&changed));
    Ok(out)
}

/// Changed spreads an edit's reply shows; the rest are named by number.
const SHOWN: usize = 8;

fn opened(changed: &Changed) -> String {
    if changed.opened {
        format!("\nOpened {} in the app.", changed.album.name)
    } else {
        String::new()
    }
}

/// The last line: what the app did.
fn said(changed: &Changed, made: bool) -> String {
    let mut out = String::new();
    if let Some(message) = &changed.message {
        out.push_str(&format!("\n{message}"));
    }
    if made {
        out.push_str(" · made and opened in the app; undo takes the build back");
    } else if changed.opened {
        out.push_str(&format!(" · opened {} in the app", changed.album.name));
    }
    out
}

/// What the build left out or placed too small, if anything.
fn notes(s: &BuildSummary) -> String {
    let mut out = String::new();
    let mix = match s.mix {
        Mix::Creative => Some("creative"),
        Mix::Mixed => Some("mixed"),
        Mix::Simple => None,
    };
    if let Some(mix) = mix {
        out.push_str(&format!(
            "\n{mix}: {} of {} spreads are album designs",
            s.designs, s.spreads
        ));
    }
    if !s.picks {
        out.push_str("\nbuilt from every photo not rejected (no picks matched)");
    }
    if s.no_room + s.too_small + s.extras > 0 {
        out.push_str(&format!(
            "\nleft out: {} no room, {} too small to print",
            s.no_room, s.too_small
        ));
        if s.extras > 0 {
            out.push_str(&format!(", {} extra burst shots", s.extras));
        }
    }
    if s.low_ppi > 0 {
        let s_ = if s.low_ppi == 1 { "" } else { "s" };
        out.push_str(&format!(
            "\nlow ppi: {} photo{s_} below the print dpi (deliver lists them)",
            s.low_ppi
        ));
    }
    out
}

/// Blueprint, title and subtitle from the arguments, or the album's own: the words of its title
/// spread (a rebuild keeps them, as in the app), else its name and the first photo's day.
fn fill(
    request: &mut BuildRequest,
    album: &Album,
    catalog: &Catalog,
    args: &BuildArgs,
) -> Result<(), String> {
    request.blueprint = match args.blueprint.as_deref().map(str::trim) {
        None | Some("") => blueprint_for_event(&album.event).map(|b| b.id.clone()),
        Some("none") => None,
        Some(id) => match blueprint(id) {
            Some(b) => Some(b.id.clone()),
            None => {
                let ids: Vec<&str> = blueprints().iter().map(|b| b.id.as_str()).collect();
                return Err(format!("No blueprint {id:?}: {} or none.", ids.join(", ")));
            }
        },
    };
    let existing = title_texts(album);
    request.title = match (&args.title, &existing) {
        (Some(t), _) => t.trim().to_owned(),
        (None, Some((t, _))) => t.clone(),
        (None, None) => album.name.clone(),
    };
    request.subtitle = match (&args.subtitle, existing) {
        (Some(s), _) => s.trim().to_owned(),
        (None, Some((_, s))) => s.unwrap_or_default(),
        (None, None) => plan_build(catalog, album, request)
            .map_err(|e| e.to_string())?
            .summary
            .first_day
            .unwrap_or_default(),
    };
    Ok(())
}

/// The title spread's title and the line under it, if the album has one.
fn title_texts(album: &Album) -> Option<(String, Option<String>)> {
    let spread = album
        .spreads
        .iter()
        .find(|s| s.template.as_deref() == Some(TITLE))?;
    let mut texts = spread.elements.iter().filter_map(|e| match e {
        Element::Text(t) if !t.text.trim().is_empty() => Some(t.text.clone()),
        _ => None,
    });
    let title = texts.next()?;
    Some((title, texts.next()))
}

/// A new album's spec, every id checked. Every wrong id is named in one reply, so one
/// retry fixes them all.
fn new_album(host: &dyn Host, name: &str, args: &BuildArgs) -> Result<NewAlbum, String> {
    let mut wrong = Vec::new();
    let presets = host.presets();
    let wanted = args.preset.as_deref().map(str::trim).unwrap_or_default();
    let preset = presets.iter().find(|p| p.id == wanted).cloned();
    if preset.is_none() {
        let ids: Vec<&str> = presets.iter().map(|p| p.id.as_str()).collect();
        wrong.push(format!("Give preset, one of: {}.", ids.join(", ")));
    }
    let style = args.style.as_deref().map(str::trim).unwrap_or_default();
    if !styles_with_tokens().any(|s| s == style) {
        let ids: Vec<&str> = styles_with_tokens().collect();
        wrong.push(format!("Give style, one of: {}.", ids.join(", ")));
    }
    let event = args.event.as_deref().map(str::trim).unwrap_or("other");
    if !events().iter().any(|e| e.id == event) {
        // "wedding" lists the weddings only; anything else lists them all.
        let all = events().iter().map(|e| e.id.as_str());
        let near: Vec<&str> = all.clone().filter(|id| id.starts_with(event)).collect();
        let ids = if near.is_empty() { all.collect() } else { near };
        wrong.push(format!(
            "No event {event:?}: {}, or leave it out (other).",
            ids.join(", ")
        ));
    }
    let Some(preset) = preset.filter(|_| wrong.is_empty()) else {
        return Err(wrong.join(" "));
    };
    Ok(NewAlbum {
        name: name.to_owned(),
        event: event.to_owned(),
        style: style.to_owned(),
        preset,
        spreads: 1,
    })
}

fn photo_choice(text: Option<&str>) -> Result<PhotoChoice, String> {
    match text.map(str::trim).unwrap_or("auto") {
        "" | "auto" => Ok(PhotoChoice::Auto),
        "picks" => Ok(PhotoChoice::Picks),
        "not_rejected" | "not-rejected" => Ok(PhotoChoice::NotRejected),
        filter => Ok(PhotoChoice::Matching(filter.to_owned())),
    }
}

fn pacing(text: &str) -> Result<album_library::Density, String> {
    use album_library::Density;
    match text.trim() {
        "airy" => Ok(Density::Airy),
        "balanced" => Ok(Density::Balanced),
        "dense" => Ok(Density::Dense),
        other => Err(format!("pacing is airy, balanced or dense, not {other:?}.")),
    }
}

fn designs(text: &str) -> Result<DesignChoice, String> {
    match text.trim() {
        "auto" => Ok(DesignChoice::Auto),
        "creative" => Ok(DesignChoice::Only(Mix::Creative)),
        "mixed" => Ok(DesignChoice::Only(Mix::Mixed)),
        "simple" => Ok(DesignChoice::Only(Mix::Simple)),
        other => Err(format!(
            "designs is auto, creative, mixed or simple, not {other:?}."
        )),
    }
}

fn has_photos(album: &Album) -> bool {
    album
        .spreads
        .iter()
        .flat_map(|s| &s.elements)
        .any(|e| matches!(e, Element::Photo(f) if f.photo.is_some()))
}

#[cfg(test)]
#[path = "design_tests.rs"]
mod tests;
