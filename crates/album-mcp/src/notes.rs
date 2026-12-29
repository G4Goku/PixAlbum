//! The client's side of an album (Step 11), after `view`'s outline: where each page stands,
//! then the open comments.
//! ```text
//! client proof 2: album approved on proof 1 (changed since); approved cover,s1-2; changes s3
//! client comments open 3:
//! s3 p0012: Make this photo brighter, please
//! s3: Can we swap the big photo?
//! s5 [changed since the proof]: Warmer, please
//! ```

use crate::albums::range_text;
use crate::host::{ClientNotes, Note, PageMark};
use crate::text::photo_id;

/// Most comments listed; the rest are counted.
pub const MAX_NOTES: usize = 20;
/// A comment is cut after this many characters.
const MAX_TEXT: usize = 100;

/// The client's answers on spreads `numbers` (empty: all, the cover's too); nothing before a
/// proof.
pub fn client_text(client: &ClientNotes, numbers: &[u32]) -> String {
    if client.proof == 0 {
        return String::new();
    }
    let wanted = |n: u32| numbers.is_empty() || numbers.contains(&n);
    let mut parts: Vec<String> = Vec::new();
    if let Some((round, changed)) = client.album {
        let since = if changed { " (changed since)" } else { "" };
        parts.push(format!("album approved on proof {round}{since}"));
    }
    for (mark, word) in [
        (PageMark::Approved, "approved"),
        (PageMark::Changes, "changes"),
        (PageMark::Changed, "changed"),
        (PageMark::Waiting, "waiting"),
        (PageMark::New, "new"),
    ] {
        let mut pages: Vec<u32> = client
            .pages
            .iter()
            .filter(|&&(n, m)| m == mark && wanted(n))
            .map(|&(n, _)| n)
            .collect();
        pages.sort_unstable();
        if pages.is_empty() {
            continue;
        }
        let mut names = Vec::new();
        if pages[0] == 0 {
            names.push("cover".to_owned());
        }
        let spreads: Vec<u32> = pages.into_iter().filter(|&n| n > 0).collect();
        if !spreads.is_empty() {
            names.push(format!("s{}", range_text(&spreads)));
        }
        parts.push(format!("{word} {}", names.join(",")));
    }
    let mut out = format!("\nclient proof {}: {}", client.proof, parts.join("; "));
    out.push_str(&notes_text(&client.notes, numbers));
    out
}

/// The open comments on spreads `numbers` (empty: all, the cover's too), or nothing.
pub fn notes_text(notes: &[Note], numbers: &[u32]) -> String {
    let mut shown: Vec<&Note> = notes
        .iter()
        .filter(|n| {
            if numbers.is_empty() {
                true
            } else {
                numbers.contains(&n.spread)
            }
        })
        .collect();
    if shown.is_empty() {
        return String::new();
    }
    shown.sort_by_key(|n| n.spread);
    let mut out = format!("\nclient comments open {}:", shown.len());
    for n in shown.iter().take(MAX_NOTES) {
        let mut head = match n.spread {
            0 => "cover".to_owned(),
            s => format!("s{s}"),
        };
        if let Some(p) = n.photo {
            head.push(' ');
            head.push_str(&photo_id(p.into()));
        }
        if n.changed {
            head.push_str(" [changed since the proof]");
        }
        out.push_str(&format!("\n{head}: {}", cut(&n.text)));
    }
    if shown.len() > MAX_NOTES {
        out.push_str(&format!(
            "\nand {} more: view spreads=… to see them",
            shown.len() - MAX_NOTES
        ));
    }
    out
}

fn cut(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= MAX_TEXT {
        flat
    } else {
        let mut short: String = flat.chars().take(MAX_TEXT - 1).collect();
        short.push('…');
        short
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(spread: u32, photo: Option<u32>, text: &str, changed: bool) -> Note {
        Note {
            spread,
            photo,
            text: text.into(),
            changed,
        }
    }

    #[test]
    fn open_comments_are_listed_by_spread() {
        let notes = vec![
            note(5, None, "Warmer,\n please", true),
            note(3, Some(12), "Make this photo brighter, please", false),
            note(0, None, "Love the cover", false),
            note(3, None, "Can we swap the big photo?", false),
        ];
        insta::assert_snapshot!(notes_text(&notes, &[]), @"

        client comments open 4:
        cover: Love the cover
        s3 p0012: Make this photo brighter, please
        s3: Can we swap the big photo?
        s5 [changed since the proof]: Warmer, please
        ");
        assert_eq!(notes_text(&notes, &[3]).lines().count(), 4);
        assert_eq!(notes_text(&notes, &[7]), "");
        assert_eq!(notes_text(&[], &[]), "");
    }

    #[test]
    fn pages_are_grouped_by_where_the_client_stands() {
        let client = ClientNotes {
            proof: 2,
            pages: vec![
                (0, PageMark::Approved),
                (1, PageMark::Approved),
                (2, PageMark::Approved),
                (3, PageMark::Changes),
                (4, PageMark::Changed),
                (5, PageMark::Approved),
                (6, PageMark::Waiting),
                (7, PageMark::Waiting),
                (8, PageMark::New),
            ],
            album: Some((1, true)),
            notes: vec![note(3, Some(12), "Brighter, please", false)],
        };
        insta::assert_snapshot!(client_text(&client, &[]), @"

        client proof 2: album approved on proof 1 (changed since); approved cover,s1-2,5; changes s3; changed s4; waiting s6-7; new s8
        client comments open 1:
        s3 p0012: Brighter, please
        ");
        insta::assert_snapshot!(client_text(&client, &[3, 4]), @"

        client proof 2: album approved on proof 1 (changed since); changes s3; changed s4
        client comments open 1:
        s3 p0012: Brighter, please
        ");
        assert_eq!(client_text(&ClientNotes::default(), &[]), "");
    }

    #[test]
    fn long_lists_and_texts_are_cut() {
        let notes: Vec<Note> = (1..=30)
            .map(|s| note(s, Some(s), &"x".repeat(300), false))
            .collect();
        let text = notes_text(&notes, &[]);
        assert_eq!(text.lines().count(), 2 + MAX_NOTES + 1);
        assert!(text.ends_with("and 10 more: view spreads=… to see them"));
        assert!(text.lines().nth(2).unwrap().ends_with('…'));
        assert!(text.len() / 4 <= 700, "{} tokens", text.len() / 4);
    }
}
