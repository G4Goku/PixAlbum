//! Export file names from the preset's pattern: `{album}`, `{spread}` and `{page}`, each with an
//! optional zero-padded width (`{spread:02}`). Names are safe on Windows, macOS and Linux.

use std::collections::HashSet;

use album_doc::Album;

use crate::cover::cover_name;
use crate::encode::Format;
use crate::settings::{ExportSettings, Split};

/// What a file holds: spread `spread` (1-based), and its page number when pages are split.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub spread: usize,
    pub page: Option<usize>,
}

/// The file name (without extension) for `slot`. When pages are split and the pattern has no
/// `{page}`, the page number is added at the end, so pages never share a name.
pub fn file_stem(pattern: &str, album: &str, slot: Slot) -> String {
    let mut out = String::new();
    let mut rest = pattern;
    let mut had_page = false;
    while let Some(start) = rest.find('{') {
        out.push_str(&rest[..start]);
        let Some(len) = rest[start..].find('}') else {
            out.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let token = &rest[start + 1..start + len];
        let (name, width) = match token.split_once(':') {
            Some((n, w)) => (n, w.parse::<usize>().unwrap_or(0)),
            None => (token, 0),
        };
        let value = match name {
            "album" => Some(album.to_owned()),
            "spread" => Some(format!("{:0width$}", slot.spread)),
            "page" => {
                had_page = true;
                Some(
                    slot.page
                        .map_or_else(String::new, |p| format!("{p:0width$}")),
                )
            }
            _ => None,
        };
        match value {
            Some(v) => out.push_str(&v),
            None => out.push_str(&rest[start..=start + len]),
        }
        rest = &rest[start + len + 1..];
    }
    out.push_str(rest);
    if let (Some(page), false) = (slot.page, had_page) {
        out.push_str(&format!("_{page:02}"));
    }
    safe(&out)
}

/// Characters no file system minds, no trailing dots or spaces, no reserved device names, at
/// most 120 characters.
pub fn safe(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    s = s.trim().trim_end_matches(['.', ' ']).to_owned();
    if s.chars().count() > 120 {
        s = s
            .chars()
            .take(120)
            .collect::<String>()
            .trim_end_matches(['.', ' '])
            .to_owned();
    }
    if s.is_empty() {
        return "album".into();
    }
    let stem = s.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit());
    if reserved {
        s.insert(0, '_');
    }
    s
}

/// Makes names unique, ignoring case (Windows and macOS do): later duplicates get " (2)",
/// " (3)" and so on.
pub fn unique(names: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    names
        .into_iter()
        .map(|name| {
            let mut candidate = name.clone();
            let mut n = 2;
            while !seen.insert(candidate.to_lowercase()) {
                candidate = format!("{name} ({n})");
                n += 1;
            }
            candidate
        })
        .collect()
}

/// Every spread's file names, in album order (whole album, so names do not depend on the
/// selection), and the cover's.
pub(crate) fn file_names(
    album: &Album,
    settings: &ExportSettings,
    format: Format,
) -> (Vec<Vec<String>>, String) {
    let pages = if settings.split == Split::Pages {
        usize::from(album.preset.pages_per_spread)
    } else {
        1
    };
    let mut flat = Vec::new();
    for i in 0..album.spreads.len() {
        for k in 0..pages {
            let page = (settings.split == Split::Pages).then_some(i * pages + k + 1);
            flat.push(format!(
                "{}.{}",
                file_stem(
                    &settings.naming,
                    &album.name,
                    Slot {
                        spread: i + 1,
                        page
                    }
                ),
                format.extension()
            ));
        }
    }
    flat.push(cover_name(album, format.extension()));
    let mut flat = unique(flat);
    let cover = flat.pop().expect("the cover's name is last");
    (flat.chunks(pages).map(<[String]>::to_vec).collect(), cover)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spread(n: usize) -> Slot {
        Slot {
            spread: n,
            page: None,
        }
    }

    #[test]
    fn patterns_fill_in_album_spread_and_page() {
        assert_eq!(
            file_stem("{album}_{spread:02}", "Anu & Rahul", spread(3)),
            "Anu & Rahul_03"
        );
        assert_eq!(file_stem("{album}-{spread}", "A", spread(12)), "A-12");
        assert_eq!(
            file_stem(
                "p{page:03}",
                "A",
                Slot {
                    spread: 2,
                    page: Some(4)
                }
            ),
            "p004"
        );
        assert_eq!(
            file_stem(
                "{album}_{spread:02}",
                "A",
                Slot {
                    spread: 2,
                    page: Some(4)
                }
            ),
            "A_02_04",
            "page added"
        );
        assert_eq!(
            file_stem("{other}_{spread", "A", spread(1)),
            "{other}_{spread",
            "unknown tokens stay"
        );
    }

    #[test]
    fn names_are_safe_everywhere() {
        assert_eq!(safe("a/b\\c:d*e?f\"g<h>i|j"), "a_b_c_d_e_f_g_h_i_j");
        assert_eq!(safe("  album.  "), "album");
        assert_eq!(safe("CON"), "_CON");
        assert_eq!(safe("com1.final"), "_com1.final");
        assert_eq!(safe("COMMON"), "COMMON");
        assert_eq!(safe("..."), "album");
        assert_eq!(safe(&"x".repeat(300)).len(), 120);
        assert_eq!(safe("വിവാഹം_01"), "വിവാഹം_01", "any script is fine");
    }

    #[test]
    fn duplicates_get_numbers() {
        let names = vec!["A_01".into(), "a_01".into(), "A_02".into(), "A_01".into()];
        assert_eq!(unique(names), ["A_01", "a_01 (2)", "A_02", "A_01 (3)"]);
    }
}
