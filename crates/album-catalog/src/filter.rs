//! The filter language shared by the Library's filter chips and MCP's `photos where=`, e.g.
//! `rating>=3 and flag:pick and (label:red or label:green) and not keyword:family`.
//! It compiles to a SQL condition over `photos p` with `?` placeholders: values are never
//! spliced into the SQL.

use rusqlite::types::Value;

use crate::analysis::{DUP, FAULTS, ISSUES};
use crate::civil::DAY_MS;

#[path = "filter_words.rs"]
mod words;

use words::{Token, clock, day, equality, glob_to_like, like_escape, split, sql_op, tokenize};

/// One line for error messages and MCP help.
pub const FILTER_HELP: &str = "rating>=3, flag:pick|reject|none, label:red|yellow|green|blue|purple|none, \
camera:\"Z 6\", keyword:bride, name:IMG_04*, date:2026-12-20 (or a..b), time:16:00..18:30, missing, \
score>=70, issue[:soft|dark|bright|noisy|none], dup (extra burst shots), dup:best, burst, checked, \
id:p12,p40; \
combine with and, or, not and brackets";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FilterError {
    #[error("Filter: {0}")]
    Invalid(String),
    #[error("Filter: `{0}` arrives with the AI features in a later version.")]
    NotYet(String),
}

type Result<T> = std::result::Result<T, FilterError>;

fn invalid(message: impl Into<String>) -> FilterError {
    FilterError::Invalid(message.into())
}

/// A compiled filter: `sql` has one `?` per entry of `params`, in order.
#[derive(Debug, Clone, PartialEq)]
pub struct Filter {
    pub sql: String,
    pub params: Vec<Value>,
}

/// Compiles a filter. An empty filter matches every photo.
pub fn parse(text: &str) -> Result<Filter> {
    let tokens = tokenize(text)?;
    if tokens.is_empty() {
        return Ok(Filter {
            sql: "1".into(),
            params: Vec::new(),
        });
    }
    let mut parser = Parser {
        tokens,
        pos: 0,
        params: Vec::new(),
    };
    let sql = parser.or_expr()?;
    if let Some(extra) = parser.tokens.get(parser.pos) {
        return Err(invalid(format!("unexpected `{}`", extra.text())));
    }
    Ok(Filter {
        sql,
        params: parser.params,
    })
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
    params: Vec<Value>,
}

fn join(parts: Vec<String>, op: &str) -> String {
    if parts.len() == 1 {
        return parts.into_iter().next().unwrap_or_default();
    }
    let wrapped: Vec<String> = parts.into_iter().map(|p| format!("({p})")).collect();
    wrapped.join(op)
}

impl Parser {
    fn at(&self, keyword: &str) -> bool {
        self.tokens.get(self.pos).is_some_and(|t| t.is(keyword))
    }

    fn or_expr(&mut self) -> Result<String> {
        let mut parts = vec![self.and_expr()?];
        while self.at("or") {
            self.pos += 1;
            parts.push(self.and_expr()?);
        }
        Ok(join(parts, " OR "))
    }

    /// Conditions side by side mean "and", as in a search box.
    fn and_expr(&mut self) -> Result<String> {
        let mut parts = vec![self.unary()?];
        loop {
            if self.at("and") {
                self.pos += 1;
            } else if !matches!(self.tokens.get(self.pos), Some(t) if *t != Token::Close && !t.is("or"))
            {
                break;
            }
            parts.push(self.unary()?);
        }
        Ok(join(parts, " AND "))
    }

    fn unary(&mut self) -> Result<String> {
        let Some(token) = self.tokens.get(self.pos).cloned() else {
            return Err(invalid("it ends too early"));
        };
        self.pos += 1;
        match token {
            t if t.is("not") => Ok(format!("NOT ({})", self.unary()?)),
            t if t.is("and") || t.is("or") => Err(invalid(format!(
                "`{}` needs a condition on each side",
                t.text()
            ))),
            Token::Open => {
                let inner = self.or_expr()?;
                if self.tokens.get(self.pos) != Some(&Token::Close) {
                    return Err(invalid("a bracket is not closed"));
                }
                self.pos += 1;
                Ok(format!("({inner})"))
            }
            Token::Close => Err(invalid("unexpected `)`")),
            Token::Word(word) => self.term(&word),
        }
    }

    fn push(&mut self, value: impl Into<Value>) {
        self.params.push(value.into());
    }

    fn term(&mut self, word: &str) -> Result<String> {
        let (field, op, value) = split(word);
        let field = field.to_ascii_lowercase();
        let needs_value = |example: &str| {
            if op.is_empty() || value.is_empty() {
                Err(invalid(format!("`{field}` needs a value, like {example}")))
            } else {
                Ok(())
            }
        };
        match field.as_str() {
            "pick" | "picks" | "picked" if op.is_empty() => Ok("p.flag = 1".into()),
            "reject" | "rejects" | "rejected" if op.is_empty() => Ok("p.flag = -1".into()),
            "missing" if op.is_empty() => Ok("p.missing = 1".into()),
            "id" | "ids" => {
                needs_value("id:p12,p40")?;
                ids(op, value)
            }
            "rating" | "stars" => {
                needs_value("rating>=3")?;
                self.rating(op, value)
            }
            "flag" => {
                needs_value("flag:pick")?;
                self.flag(op, value)
            }
            "label" | "color" | "colour" => {
                needs_value("label:red")?;
                self.label(op, value)
            }
            "camera" => {
                needs_value("camera:\"Z 6\"")?;
                self.push(format!("%{}%", like_escape(value)));
                Ok("p.cam_key IN (SELECT key FROM cameras \
                    WHERE COALESCE(make, '') || ' ' || COALESCE(model, '') LIKE ? ESCAPE '\\')"
                    .into())
            }
            "keyword" | "tag" => {
                needs_value("keyword:bride")?;
                self.push(value.to_string());
                Ok("p.id IN (SELECT pk.photo_id FROM photo_keywords pk \
                    JOIN keywords k ON k.id = pk.keyword_id WHERE k.name = ?)"
                    .into())
            }
            "name" | "file" => {
                needs_value("name:IMG_04*")?;
                let pattern = if value.contains(['*', '?']) {
                    glob_to_like(value)
                } else {
                    format!("%{}%", like_escape(value))
                };
                self.push(pattern);
                Ok("p.name LIKE ? ESCAPE '\\'".into())
            }
            "date" => {
                needs_value("date:2026-12-20")?;
                self.date(op, value)
            }
            "time" => {
                needs_value("time:16:00..18:30")?;
                self.time(value)
            }
            "score" => {
                needs_value("score>=70")?;
                self.score(op, value)
            }
            "issue" | "issues" if op.is_empty() => Ok(checks(&format!("issues & {FAULTS} <> 0"))),
            "issue" | "issues" => {
                needs_value("issue:soft")?;
                issue(op, value)
            }
            "soft" | "dark" | "bright" | "noisy" if op.is_empty() => issue(":", &field),
            "sharp" if op.is_empty() => Ok(checks("issues & 1 = 0")),
            "dup" | "dups" | "duplicate" | "duplicates" => {
                match (op, value.to_ascii_lowercase().as_str()) {
                    ("", _) => Ok(checks(&format!("issues & {DUP} <> 0"))),
                    (":" | "=", "best") => Ok(checks("grp = photo_id")),
                    _ => Err(invalid(
                        "use dup for the extra shots of a burst, dup:best for the best ones",
                    )),
                }
            }
            "burst" | "bursts" if op.is_empty() => Ok(checks("grp IS NOT NULL")),
            "checked" | "analysed" | "analyzed" if op.is_empty() => Ok(checks("1")),
            "shortlist" => Err(invalid(
                "`shortlist` works in Claude Code's photos and view, as shortlist:250",
            )),
            "faces" | "face" | "person" | "people" | "moment" | "eyes" | "smile" | "used" => {
                Err(FilterError::NotYet(field))
            }
            _ => Err(invalid(format!(
                "`{field}` is not something photos can be filtered by. Try: {FILTER_HELP}"
            ))),
        }
    }

    fn rating(&mut self, op: &str, value: &str) -> Result<String> {
        let star = |v: &str| {
            v.parse::<u8>()
                .ok()
                .filter(|n| *n <= 5)
                .ok_or_else(|| invalid("a rating is a number from 0 to 5"))
        };
        if let Some((low, high)) = value.split_once("..") {
            let (low, high) = (star(low)?, star(high)?);
            self.push(i64::from(low.min(high)));
            self.push(i64::from(low.max(high)));
            return Ok("p.rating BETWEEN ? AND ?".into());
        }
        let n = star(value)?;
        self.push(i64::from(n));
        Ok(format!("p.rating {} ?", sql_op(op)?))
    }

    /// The keep score, 0–100: `score>=70`, `score:60..80`.
    fn score(&mut self, op: &str, value: &str) -> Result<String> {
        let number = |v: &str| {
            v.parse::<u8>()
                .ok()
                .filter(|n| *n <= 100)
                .ok_or_else(|| invalid("a score is a number from 0 to 100"))
        };
        if let Some((low, high)) = value.split_once("..") {
            let (low, high) = (number(low)?, number(high)?);
            self.push(i64::from(low.min(high)));
            self.push(i64::from(low.max(high)));
            return Ok(checks("score BETWEEN ? AND ?"));
        }
        let n = number(value)?;
        self.push(i64::from(n));
        Ok(checks(&format!("score {} ?", sql_op(op)?)))
    }

    fn flag(&mut self, op: &str, value: &str) -> Result<String> {
        let flag: i64 = match value.to_ascii_lowercase().as_str() {
            "pick" | "picks" | "picked" => 1,
            "reject" | "rejects" | "rejected" => -1,
            "none" | "unflagged" => 0,
            _ => return Err(invalid("flag is pick, reject or none")),
        };
        self.push(flag);
        Ok(format!("p.flag {} ?", equality(op)?))
    }

    fn label(&mut self, op: &str, value: &str) -> Result<String> {
        let value = value.to_ascii_lowercase();
        let negate = equality(op)? == "<>";
        if value == "none" {
            return Ok(format!(
                "p.label IS {}NULL",
                if negate { "NOT " } else { "" }
            ));
        }
        if !["red", "yellow", "green", "blue", "purple"].contains(&value.as_str()) {
            return Err(invalid("label is red, yellow, green, blue, purple or none"));
        }
        self.push(value);
        Ok(format!("p.label IS {}?", if negate { "NOT " } else { "" }))
    }

    /// Whole days of capture time: `date:2026-12-20`, `date:2026-12-20..2026-12-22`, `date>=…`.
    fn date(&mut self, op: &str, value: &str) -> Result<String> {
        let (from, to) = match value.split_once("..") {
            Some((a, b)) if matches!(op, ":" | "=") => (day(a)?, day(b)? + 1),
            Some(_) => return Err(invalid("use date:a..b for a range of days")),
            None => {
                let d = day(value)?;
                match op {
                    ":" | "=" => (d, d + 1),
                    ">=" => return self.since(d),
                    ">" => return self.since(d + 1),
                    "<" => return self.before(d),
                    "<=" => return self.before(d + 1),
                    _ => return Err(invalid(format!("`date{op}` is not supported"))),
                }
            }
        };
        self.push(from * DAY_MS);
        self.push(to * DAY_MS);
        Ok("p.taken_ms >= ? AND p.taken_ms < ?".into())
    }

    fn since(&mut self, day: i64) -> Result<String> {
        self.push(day * DAY_MS);
        Ok("p.taken_ms >= ?".into())
    }

    fn before(&mut self, day: i64) -> Result<String> {
        self.push(day * DAY_MS);
        Ok("p.taken_ms < ?".into())
    }

    /// Time of day, any date: `time:16:00..18:30` includes 18:30. A range may cross midnight.
    fn time(&mut self, value: &str) -> Result<String> {
        let Some((from, to)) = value.split_once("..") else {
            return Err(invalid("use a range of times, like time:16:00..18:30"));
        };
        let (from, to) = (clock(from)?, clock(to)? + 60_000);
        self.push(from);
        self.push(to);
        let of_day = "(p.taken_ms % 86400000)";
        Ok(if from < to {
            format!("{of_day} >= ? AND {of_day} < ?")
        } else {
            format!("({of_day} >= ? OR {of_day} < ?)")
        })
    }
}

/// Photos by id, as Claude Code writes them: `id:p12,p40`. The numbers go into the SQL as they
/// are: they are parsed, and a long list would pass the limit on parameters.
fn ids(op: &str, value: &str) -> Result<String> {
    let negate = if equality(op)? == "<>" { "NOT " } else { "" };
    let ids = value
        .split(',')
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(|id| {
            id.trim_start_matches(['p', 'P'])
                .parse::<u32>()
                .map(|n| n.to_string())
                .map_err(|_| invalid(format!("`{id}` is not a photo id, like p12")))
        })
        .collect::<Result<Vec<_>>>()?;
    if ids.is_empty() {
        return Err(invalid("`id` needs photo ids, like id:p12,p40"));
    }
    Ok(format!("p.id {negate}IN ({})", ids.join(",")))
}

/// Photos the shoot pass has judged, and for which `condition` holds on their checks.
/// Unchecked photos never match, so `not issue` also lists photos still waiting.
fn checks(condition: &str) -> String {
    format!("p.id IN (SELECT photo_id FROM analysis WHERE score IS NOT NULL AND ({condition}))")
}

/// `issue:soft` (any of the faults by name), `issue:none` (checked and clean), `issue!=dark`.
fn issue(op: &str, value: &str) -> Result<String> {
    let negate = equality(op)? == "<>";
    let value = value.to_ascii_lowercase();
    let condition = if value == "none" {
        checks(&format!("issues & {FAULTS} = 0"))
    } else {
        let bit = ISSUES
            .iter()
            .find(|(bit, name)| *name == value && bit & FAULTS != 0)
            .map(|(bit, _)| *bit)
            .ok_or_else(|| invalid("issue is soft, dark, bright, noisy or none"))?;
        checks(&format!("issues & {bit} <> 0"))
    };
    Ok(if negate {
        format!("NOT ({condition})")
    } else {
        condition
    })
}

#[cfg(test)]
#[path = "filter_tests.rs"]
mod tests;
