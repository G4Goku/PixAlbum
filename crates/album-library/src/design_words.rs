//! Splits an edit op into words: plain ones, quoted text ("Our day", or with curly quotes) and
//! `key=value` options whose value may be quoted (`font="Great Vibes"`). `\n` in quoted text is a
//! line break.

use crate::error::{LibraryError, Result};

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Word {
    Plain(String),
    Quoted(String),
    Pair(String, String),
}

const QUOTES: [char; 3] = ['"', '\u{201C}', '\u{201D}'];

pub(crate) fn words(text: &str) -> Result<Vec<Word>> {
    let mut out = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        if let Some(inner) = rest.strip_prefix(QUOTES) {
            let (quoted, after) = closing(inner, text)?;
            out.push(Word::Quoted(quoted));
            rest = after;
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            let word = &rest[..end];
            match word.split_once('=') {
                Some((key, value)) if is_key(key) => {
                    if let Some(inner) = rest[key.len() + 1..].strip_prefix(QUOTES) {
                        let (quoted, after) = closing(inner, text)?;
                        out.push(Word::Pair(key.to_ascii_lowercase(), quoted));
                        rest = after;
                        rest = rest.trim_start();
                        continue;
                    }
                    out.push(Word::Pair(key.to_ascii_lowercase(), value.to_owned()));
                }
                _ => out.push(Word::Plain(word.to_owned())),
            }
            rest = &rest[end..];
        }
        rest = rest.trim_start();
    }
    Ok(out)
}

/// The quoted text up to its closing quote, and what follows it.
fn closing<'a>(inner: &'a str, op: &str) -> Result<(String, &'a str)> {
    let end = inner
        .find(QUOTES)
        .ok_or_else(|| LibraryError::Invalid(format!("A quote in {op:?} is not closed.")))?;
    let close = inner[end..].chars().next().map_or(1, char::len_utf8);
    Ok((inner[..end].replace("\\n", "\n"), &inner[end + close..]))
}

fn is_key(key: &str) -> bool {
    !key.is_empty() && key.chars().all(|c| c.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(w: &str) -> Word {
        Word::Plain(w.into())
    }

    #[test]
    fn splits_plain_quoted_and_options() {
        let w =
            words("s3 add \u{201C}Our day\u{201D} font=\"Great Vibes\" size=36 at=bottom").unwrap();
        assert_eq!(
            w,
            vec![
                plain("s3"),
                plain("add"),
                Word::Quoted("Our day".into()),
                Word::Pair("font".into(), "Great Vibes".into()),
                Word::Pair("size".into(), "36".into()),
                Word::Pair("at".into(), "bottom".into()),
            ]
        );
        assert_eq!(
            words("s1 \"Line one\\nLine two\"").unwrap()[1],
            Word::Quoted("Line one\nLine two".into())
        );
        assert_eq!(words("s1 \"\"").unwrap()[1], Word::Quoted(String::new()));
        // An equals sign inside text is not an option.
        assert_eq!(words("2+2=4").unwrap(), vec![plain("2+2=4")]);
    }

    #[test]
    fn an_unclosed_quote_is_refused() {
        let err = words("s3 \"Our day").unwrap_err().to_string();
        assert!(err.contains("not closed"), "{err}");
        assert!(words("s3 font=\"Lora").is_err());
    }
}
