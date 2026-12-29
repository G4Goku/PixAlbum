//! The tools' words: reading their arguments and writing short answers (ids like `p0412`,
//! `a|b|c` tables, one-line summaries).

use album_catalog::{FAULTS, ISSUES, LibraryCounts, PhotoPage, PhotoRow, PhotoSort, format_ms};
use album_doc::CustomFonts;
use album_jobs::{JobKind, JobProgress, JobState};

pub const DEFAULT_LIMIT: u32 = 50;
pub const MAX_LIMIT: u32 = 200;
/// A table stops before this many characters (about 6k tokens); the rest is the next page.
pub const MAX_TABLE_CHARS: usize = 24_000;

pub fn photo_id(id: i64) -> String {
    format!("p{id:04}")
}

/// Ids from `["p0412", "p0415 p0420", "17"]`: words split on spaces and commas, `p` optional.
pub fn parse_ids(items: &[String]) -> Result<Vec<i64>, String> {
    let mut ids = Vec::new();
    let mut bad = Vec::new();
    let words = items
        .iter()
        .flat_map(|s| s.split(|c: char| c == ',' || c.is_whitespace()))
        .filter(|w| !w.is_empty());
    for word in words {
        let digits = word.strip_prefix(['p', 'P']).unwrap_or(word);
        match digits.parse::<i64>() {
            Ok(id) if id > 0 => ids.push(id),
            _ => bad.push(word),
        }
    }
    if !bad.is_empty() {
        return Err(format!(
            "Not photo ids: {}. Ids look like p0412.",
            bad.join(", ")
        ));
    }
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Id,
    Name,
    Folder,
    Date,
    Time,
    Rating,
    Flag,
    Label,
    Camera,
    Size,
    Keywords,
    Missing,
    Score,
    Issues,
    Dup,
}

const FIELDS: [(&str, Field); 15] = [
    ("id", Field::Id),
    ("name", Field::Name),
    ("folder", Field::Folder),
    ("date", Field::Date),
    ("time", Field::Time),
    ("rating", Field::Rating),
    ("flag", Field::Flag),
    ("label", Field::Label),
    ("camera", Field::Camera),
    ("size", Field::Size),
    ("keywords", Field::Keywords),
    ("missing", Field::Missing),
    ("score", Field::Score),
    ("issues", Field::Issues),
    ("dup", Field::Dup),
];

pub const DEFAULT_FIELDS: [Field; 6] = [
    Field::Id,
    Field::Name,
    Field::Time,
    Field::Rating,
    Field::Flag,
    Field::Label,
];

impl Field {
    fn name(self) -> &'static str {
        FIELDS
            .iter()
            .find(|(_, f)| *f == self)
            .map_or("?", |(n, _)| n)
    }
}

/// `"id,name,time"` (commas, spaces or `|`); none gives [`DEFAULT_FIELDS`].
pub fn parse_fields(text: Option<&str>) -> Result<Vec<Field>, String> {
    let Some(text) = text.map(str::trim).filter(|t| !t.is_empty()) else {
        return Ok(DEFAULT_FIELDS.to_vec());
    };
    let mut out = Vec::new();
    let words = text
        .split(|c: char| c == ',' || c == '|' || c.is_whitespace())
        .filter(|w| !w.is_empty());
    for word in words {
        let field = FIELDS
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(word))
            .map(|(_, f)| *f)
            .ok_or_else(|| {
                let names: Vec<&str> = FIELDS.iter().map(|(n, _)| *n).collect();
                format!("Unknown field `{word}`. Fields: {}.", names.join(", "))
            })?;
        if !out.contains(&field) {
            out.push(field);
        }
    }
    Ok(out)
}

/// `time` (default), `name`, `rating` or `imported`; `-` in front sorts the other way.
pub fn parse_sort(text: Option<&str>) -> Result<(PhotoSort, bool), String> {
    let text = text.map_or("", str::trim);
    let (descending, name) = match text.strip_prefix('-') {
        Some(rest) => (true, rest.trim()),
        None => (false, text),
    };
    let sort = match name.to_ascii_lowercase().as_str() {
        "" | "time" => PhotoSort::Time,
        "name" => PhotoSort::Name,
        "rating" => PhotoSort::Rating,
        "imported" | "import" => PhotoSort::Imported,
        "score" => PhotoSort::Score,
        _ => {
            return Err(format!(
                "Unknown sort `{text}`. Sorts: time, name, rating, score, imported; - in front for descending."
            ));
        }
    };
    Ok((sort, descending))
}

/// The `next=c50` of an earlier page as an offset; none starts at the top.
pub fn parse_cursor(text: Option<&str>) -> Result<u32, String> {
    match text.map(str::trim).filter(|t| !t.is_empty()) {
        None => Ok(0),
        Some(t) => t
            .strip_prefix("next=")
            .unwrap_or(t)
            .strip_prefix('c')
            .and_then(|n| n.parse().ok())
            .ok_or_else(|| format!("Unknown cursor `{t}`: pass next= from the previous page.")),
    }
}

pub fn clamp_limit(limit: Option<u32>) -> u32 {
    limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT)
}

/// A header, one `a|b|c` line per photo, then where the page sits: `1-50 of 312 · next=c50`.
pub fn table(page: &PhotoPage, fields: &[Field], offset: u32) -> String {
    if page.total == 0 {
        return "No photos match.".into();
    }
    if page.rows.is_empty() {
        return format!(
            "The list ends at {}; start again without a cursor.",
            page.total
        );
    }
    let header: Vec<&str> = fields.iter().map(|f| f.name()).collect();
    let mut out = header.join("|");
    out.push('\n');
    let mut shown = 0u32;
    for row in &page.rows {
        let line: Vec<String> = fields.iter().map(|f| cell(row, *f)).collect();
        let line = line.join("|");
        if shown > 0 && out.len() + line.len() + 40 > MAX_TABLE_CHARS {
            break;
        }
        out.push_str(&line);
        out.push('\n');
        shown += 1;
    }
    let end = offset + shown;
    out.push_str(&format!("{}-{end} of {}", offset + 1, page.total));
    if end < page.total {
        out.push_str(&format!(" · next=c{end}"));
    }
    out
}

fn cell(row: &PhotoRow, field: Field) -> String {
    let taken = || row.taken_ms.map(format_ms);
    let text = match field {
        Field::Id => photo_id(row.id),
        Field::Name => row.name.clone(),
        Field::Folder => row.folder.clone(),
        Field::Date => taken().map(|t| t[..10].to_string()).unwrap_or_default(),
        Field::Time => taken().map(|t| t[11..].to_string()).unwrap_or_default(),
        Field::Rating => row.rating.to_string(),
        Field::Flag => flag_name(row.flag).to_string(),
        Field::Label => row.label.clone().unwrap_or_default(),
        Field::Camera => row.camera.clone().unwrap_or_default(),
        Field::Size if row.width == 0 || row.height == 0 => String::new(),
        Field::Size => format!("{}x{}", row.width, row.height),
        Field::Keywords => row.keywords.join(", "),
        Field::Missing if row.missing => "missing".into(),
        Field::Missing => String::new(),
        Field::Score => row.score.map(|s| s.to_string()).unwrap_or_default(),
        Field::Issues => issue_words(row.issues),
        Field::Dup => match row.group {
            Some(best) if best == row.id => "best".into(),
            Some(best) => format!("of {}", photo_id(best)),
            None => String::new(),
        },
    };
    // A cell must not break the table.
    text.replace(['|', '\n', '\r'], " ")
}

/// `soft dark`: the faults by name, without dup (the dup field shows that).
fn issue_words(issues: u8) -> String {
    let words: Vec<&str> = ISSUES
        .iter()
        .filter(|(bit, _)| issues & bit & FAULTS != 0)
        .map(|(_, name)| *name)
        .collect();
    words.join(" ")
}

fn flag_name(flag: i8) -> &'static str {
    match flag {
        1 => "pick",
        -1 => "reject",
        _ => "",
    }
}

/// `pick`, `reject` or `none` as the catalog's 1, -1 or 0.
pub fn parse_flag(text: &str) -> Result<i8, String> {
    match text.trim().to_ascii_lowercase().as_str() {
        "pick" | "picked" => Ok(1),
        "reject" | "rejected" => Ok(-1),
        "none" | "unflag" | "" => Ok(0),
        _ => Err(format!("Unknown flag `{text}`. Flags: pick, reject, none.")),
    }
}

/// Two or three lines: the project, its counts, and any running or just-finished job.
pub fn status(
    version: &str,
    project: Option<(&str, &LibraryCounts)>,
    jobs: &[JobProgress],
) -> String {
    let mut out = format!("PixAlbum {version}");
    match project {
        None => out.push_str("\nNo project open: open one in PixAlbum."),
        Some((name, c)) => {
            out.push_str(&format!(" · project {name}\n"));
            out.push_str(&format!(
                "photos {} · picks {} · rejects {} · rated {} · labelled {}",
                c.photos, c.picks, c.rejects, c.rated, c.labelled
            ));
            if c.missing > 0 {
                out.push_str(&format!(" · missing {} (find them in the app)", c.missing));
            }
            if c.without_preview > 0 {
                out.push_str(&format!(" · without preview {}", c.without_preview));
            }
            if c.photos > 0 {
                out.push_str(&checks_line(c));
            }
        }
    }
    for job in jobs.iter().filter(|j| j.state == JobState::Running) {
        out.push_str(&format!(
            "\njob {} running {}/{}: {}",
            kind_name(job.kind),
            job.done,
            job.total,
            job.message
        ));
    }
    if let Some(job) = jobs.iter().rev().find(|j| j.state != JobState::Running) {
        let state = match job.state {
            JobState::Done => "done",
            JobState::Cancelled => "cancelled",
            JobState::Failed => "failed",
            JobState::Running => "running",
        };
        out.push_str(&format!(
            "\nlast job {} {state}: {}",
            kind_name(job.kind),
            job.message
        ));
    }
    out
}

/// Own fonts named in `status`.
const MAX_FONTS: usize = 20;

/// The user's own fonts, as a line of `status`; empty when there are none.
pub fn own_fonts(fonts: &CustomFonts) -> String {
    let names: Vec<&str> = fonts.own().map(|f| f.family.as_str()).collect();
    if names.is_empty() {
        return String::new();
    }
    let more = match names.len().saturating_sub(MAX_FONTS) {
        0 => String::new(),
        n => format!(", +{n} more"),
    };
    let shown = &names[..names.len().min(MAX_FONTS)];
    format!("\nown fonts: {}{more}", shown.join(", "))
}

/// `checked 480/500 · soft 12 · dark 3 · extra burst shots 40`; counts of 0 are left out.
fn checks_line(c: &LibraryCounts) -> String {
    let mut line = format!("\nchecked {}/{}", c.checked, c.photos);
    for (n, what) in [
        (c.soft, "soft"),
        (c.dark, "dark"),
        (c.bright, "bright"),
        (c.noisy, "noisy"),
        (c.extras, "extra burst shots"),
    ] {
        if n > 0 {
            line.push_str(&format!(" · {what} {n}"));
        }
    }
    line
}

fn kind_name(kind: JobKind) -> &'static str {
    match kind {
        JobKind::Import => "import",
        JobKind::Previews => "previews",
        JobKind::Relink => "relink",
        JobKind::Export => "export",
        JobKind::Analysis => "checks",
        JobKind::Proof => "proof",
        JobKind::Carousel => "carousel",
        JobKind::ContactSheet => "contact sheet",
    }
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
