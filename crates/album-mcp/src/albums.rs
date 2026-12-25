//! Which album and which spreads a tool means: by id or name, or the open or only album;
//! spread ranges like `1-10,12`.

use crate::host::AlbumBrief;

/// The album asked for, or the open one, or the only one.
pub(crate) fn pick<'a>(
    albums: &'a [AlbumBrief],
    wanted: Option<&str>,
) -> Result<&'a AlbumBrief, String> {
    if albums.is_empty() {
        return Err("No albums yet: build new=\"Name\" makes one.".into());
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
    parse_numbers(text, count, "Spreads")
}

/// Like `parse_range`, for numbered items such as photos in a list: `what` names them.
pub(crate) fn parse_numbers(
    text: Option<&str>,
    count: u32,
    what: &str,
) -> Result<Vec<u32>, String> {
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
            return Err(format!("{what} are 1 to {count}; {n} is not one."));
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
pub(crate) fn range_text(numbers: &[u32]) -> String {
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
