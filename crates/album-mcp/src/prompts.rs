//! Prompts Claude Code shows as slash commands (`/mcp__pixalbum__design_album`): the efficient
//! path through the tools for designing an album from a brief, and a read-only review. Each
//! stays under 400 tokens, since it is read in full when used.

use rmcp::model::{GetPromptResult, JsonObject, Prompt, PromptArgument, PromptMessage, Role};
use serde_json::Value;

pub(crate) const DESIGN: &str = "design_album";
pub(crate) const REVIEW: &str = "review_album";

const DESIGN_STEPS: &str = "\
Aim for 15 or fewer calls: batch, and don't re-read what a reply showed.
1. status: the project and its photo counts. Never list every photo.
2. Photos: build takes the picks, else all not rejected. For a focus the brief names, count it \
with photos where=\"keyword:family\" limit=5 (or stars, labels), then build \
photos=\"keyword:family or flag:pick\". Don't change the user's marks.
3. build new=\"<name>\" preset=… style=… (e.g. square-12, royal-heritage), event only if you \
know its id, spreads as asked, words=true only if the user asks for words. A wrong id lists the right ones. The reply is the outline.
4. view mode=overview: every spread in one image. Judge pacing, variety, chapter openers.
5. Weak spreads only: one view mode=sheet spreads=… for them all; view spreads=N mode=layouts \
lists other layouts.
6. edit: all changes in one or two batches (pixalbum://help/ops: photos, hero, layout, crop, \
frames, text, background, swap, move). All or nothing: fix the op the error names and resend. \
The reply says what changed: don't view to check.
7. deliver once, at the end. Fix errors with edit; name the warnings left.
8. End with a short summary: chapters, what you changed and why, what is left for the user. \
Changes show live in the app; Ctrl+Z undoes them.";

const REVIEW_STEPS: &str = "\
Change nothing until the user agrees.
1. Read: view (the outline), view mode=overview and deliver (preflight). A detail sheet \
(view mode=sheet spreads=…) only for spreads worth a close look.
2. Critique briefly, best points first: pacing (dense or empty runs), variety (neighbours \
alike, repeated layouts), chapter openers (a strong hero, the chapter's title), text \
(readable, in the style), print problems (red PPI tags, preflight).
3. Propose fixes as edit ops grouped by spread, ready to send as one batch, e.g. \
hero s7 p0123, layout s12 next, frames s* border 0.5 #C9A227.
4. When the user says so, apply them with one edit call and report what changed.";

/// The prompts, with their arguments.
pub(crate) fn list() -> Vec<Prompt> {
    let arg = |name: &str, about: &str, required: bool| {
        PromptArgument::new(name)
            .with_description(about)
            .with_required(required)
    };
    vec![
        Prompt::new(
            DESIGN,
            Some("Design an album from a brief, in few calls"),
            Some(vec![
                arg("brief", "What the album should be", true),
                arg("size", "Size id, e.g. sheet-12x36", false),
                arg("style", "Style id, e.g. royal-heritage", false),
                arg("event", "Event id, e.g. wedding-kerala", false),
                arg("spreads", "Spreads in all", false),
            ]),
        ),
        Prompt::new(
            REVIEW,
            Some("Critique an album and propose edits"),
            Some(vec![arg(
                "album",
                "Album id or name; default: the open one",
                false,
            )]),
        ),
    ]
}

/// The prompt `name` with `args` filled in, as one user message.
pub(crate) fn get(name: &str, args: Option<&JsonObject>) -> Result<GetPromptResult, String> {
    let text = |key: &str| -> Option<String> {
        match args?.get(key)? {
            Value::String(s) => Some(s.trim().to_owned()).filter(|s| !s.is_empty()),
            Value::Number(n) => Some(n.to_string()),
            _ => None,
        }
    };
    let body = match name {
        DESIGN => {
            let brief = text("brief").ok_or("design_album needs a brief.")?;
            let options = [
                ("size", "Size"),
                ("style", "Style"),
                ("event", "Event"),
                ("spreads", "Spreads"),
            ];
            let asked: Vec<String> = options
                .iter()
                .filter_map(|(key, label)| text(key).map(|v| format!("{label}: {v}.")))
                .collect();
            let mut out = format!("Design a PixAlbum album from this brief: {brief}\n");
            if !asked.is_empty() {
                out.push_str(&asked.join(" "));
                out.push('\n');
            }
            out.push_str(DESIGN_STEPS);
            out
        }
        REVIEW => {
            let album = text("album").map_or_else(
                || "the album open in the app (or the only one)".to_owned(),
                |a| format!("album {a:?} (pass album={a:?} to each tool)"),
            );
            format!("Review {album} in PixAlbum and propose improvements.\n{REVIEW_STEPS}")
        }
        other => return Err(format!("No prompt {other:?}: {DESIGN} or {REVIEW}.")),
    };
    Ok(GetPromptResult::new(vec![PromptMessage::new_text(
        Role::User,
        body,
    )]))
}

#[cfg(test)]
#[path = "prompts_tests.rs"]
mod tests;
