//! The words of a filter: tokens, field/operator/value splits, comparisons, dates, times and
//! `LIKE` patterns. The grammar lives in `filter.rs`.

use super::{Result, invalid};
use crate::civil::days_from_civil;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Token {
    Open,
    Close,
    Word(String),
}

impl Token {
    pub(super) fn text(&self) -> &str {
        match self {
            Token::Open => "(",
            Token::Close => ")",
            Token::Word(w) => w,
        }
    }

    pub(super) fn is(&self, keyword: &str) -> bool {
        matches!(self, Token::Word(w) if w.eq_ignore_ascii_case(keyword))
    }
}

/// Words are runs without spaces or brackets; a quoted part may hold both: `camera:"Z 6"`.
pub(super) fn tokenize(text: &str) -> Result<Vec<Token>> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == '(' || c == ')' {
            chars.next();
            out.push(if c == '(' { Token::Open } else { Token::Close });
        } else {
            let mut word = String::new();
            while let Some(&c) = chars.peek() {
                if c.is_whitespace() || c == '(' || c == ')' {
                    break;
                }
                chars.next();
                if c != '"' {
                    word.push(c);
                    continue;
                }
                let mut closed = false;
                for q in chars.by_ref() {
                    if q == '"' {
                        closed = true;
                        break;
                    }
                    word.push(q);
                }
                if !closed {
                    return Err(invalid("a quote is not closed"));
                }
            }
            out.push(Token::Word(word));
        }
    }
    Ok(out)
}

/// `rating>=3` → ("rating", ">=", "3"); `pick` → ("pick", "", "").
pub(super) fn split(word: &str) -> (&str, &str, &str) {
    let Some(i) = word.find([':', '=', '<', '>', '!']) else {
        return (word, "", "");
    };
    let rest = &word[i..];
    let len = if rest.starts_with(">=") || rest.starts_with("<=") || rest.starts_with("!=") {
        2
    } else {
        1
    };
    (&word[..i], &rest[..len], &rest[len..])
}

pub(super) fn sql_op(op: &str) -> Result<&'static str> {
    Ok(match op {
        ":" | "=" => "=",
        "!=" => "<>",
        ">=" => ">=",
        "<=" => "<=",
        ">" => ">",
        "<" => "<",
        _ => return Err(invalid(format!("`{op}` is not a comparison"))),
    })
}

pub(super) fn equality(op: &str) -> Result<&'static str> {
    match op {
        ":" | "=" => Ok("="),
        "!=" => Ok("<>"),
        _ => Err(invalid(format!("`{op}` does not work here; use : or !="))),
    }
}

/// `2026-12-20` → days since 1970.
pub(super) fn day(text: &str) -> Result<i64> {
    let bad = || invalid(format!("`{text}` is not a date like 2026-12-20"));
    let mut parts = text.splitn(3, '-');
    let (Some(y), Some(m), Some(d)) = (parts.next(), parts.next(), parts.next()) else {
        return Err(bad());
    };
    let (y, m, d): (i64, u32, u32) = (
        y.parse().map_err(|_| bad())?,
        m.parse().map_err(|_| bad())?,
        d.parse().map_err(|_| bad())?,
    );
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(bad());
    }
    Ok(days_from_civil(y, m, d))
}

/// `16:30` → milliseconds after midnight.
pub(super) fn clock(text: &str) -> Result<i64> {
    let bad = || invalid(format!("`{text}` is not a time like 16:30"));
    let (h, m) = text.split_once(':').ok_or_else(bad)?;
    let (h, m): (i64, i64) = (h.parse().map_err(|_| bad())?, m.parse().map_err(|_| bad())?);
    if !(0..24).contains(&h) || !(0..60).contains(&m) {
        return Err(bad());
    }
    Ok((h * 60 + m) * 60_000)
}

pub(super) fn like_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// `IMG_04*` → `IMG\_04%`.
pub(super) fn glob_to_like(glob: &str) -> String {
    like_escape(glob).replace('*', "%").replace('?', "_")
}
