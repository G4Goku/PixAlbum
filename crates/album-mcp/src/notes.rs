//! The client's open comments on an album (Step 11), listed after `view`'s outline:
//! ```text
//! client comments open 3:
//! s3 p0012: Make this photo brighter, please
//! s3: Can we swap the big photo?
//! s5 [changed since the proof]: Warmer, please
//! ```

use crate::host::Note;
use crate::text::photo_id;

/// Most comments listed; the rest are counted.
pub const MAX_NOTES: usize = 20;
/// A comment is cut after this many characters.
const MAX_TEXT: usize = 100;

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
