# Step 9B: a skill for Claude Code

Goal: Claude Code culls, designs and checks albums in PixAlbum with the studio's own knowledge, at few tokens. Owner's choices (2026-12-30): one skill with the parts **cull, design, check**; culling looks at a **shortlist**, not at every photo.

**Principle:** what a rule can decide is in the app and costs no tokens; what needs an eye is in the skill.

Done when: each part runs live from start to stop; a cull of a normal shoot costs under 25k tokens and a 15-leaf design about 15k; every word of the skill that names something in the app is tested.

## In the app (MCP stays at 7 tools)
- **`id:p12,p40`** in filters (`album-catalog/src/filter.rs`), everywhere filters work.
- **`shortlist:250`** in MCP `photos` and `view` (`album-library/src/shortlist.rs`): about that many photos. Picks and stars always; then the best of equal runs of time in each part of the day (`Chapters::split`, `share_spreads`, `worth`). No rejects, missing files or extra burst shots; no faulty photos, unless a part of the day has no others (a dark hall is not lost).
- **Close look:** a sheet of few photos draws them large, from the 2048 px previews (4: about 500 px each, 1: 1,000 px).
- **`view mode=designs`** (`album-mcp/src/view_designs.rs`): the album designs with exactly a spread's number of photos, unused ones first, with their ideas. Eight for one spread, three each for up to 12 spreads. `designs rise` keeps one idea; designs with places for words only with `designs words`. The ideas (`patterns` in `album_designs.json`) come from the owner's notes on the six albums.
- **`view mode=check`** (`album-library/src/album_check.rs`, `album-mcp/src/view_check.rs`): the spreads worth a look and why. A photo over the fold, a crop showing under 40 %, a photo or a burst twice, the same layout within five spreads, sharp photos on sharp ones.

## The skill: `skills/pixalbum/`
- `SKILL.md` (which part, the owner's rules), then one of `cull.md`, `design.md` (with `patterns.md`) or `check.md`, and one of `events/*.md`: Hindu, Christian and Muslim weddings, baptism, naming day, first rice, birthday, other.
- Condensed from the owner's `album-designer` skill, without client names. That skill stays, for layered PSDs made without the app; its description points here for albums in PixAlbum.
- `pnpm skill:sync` copies it to `~/.claude/skills/pixalbum`. Edit it here, not there.
- `cargo test -p album-mcp skill -q`: size of each file; every filter, mode, op, pattern, event, style and size it names exists.
- Cull, then `/clear`, then design: the picks are in the app, so the sheets are not paid for twice.
- `hero` and `photos` lay a spread out plain, so the skill sets photos first, then the design, then `swap` for the large frame.

## Live runs (2026-12-30)
In Claude Code 2.1 (`claude -p`, only PixAlbum's MCP server and the skill), a generated shoot of 230 photos (four parts of a day, bursts, blurred ones), 12 leaves of 36 × 12 in, in a separate test copy of the app. Tokens are PixAlbum's share: tool definitions, replies, pictures at width × height / 750, the skill's files and Claude's own words; not Claude Code's own prompt or thinking.

| Part | Calls | Pictures | Tokens | Time |
|---|---|---|---|---|
| Cull: 230 photos to 80 picks, 8 with five stars | 15 | 8 | 14.1k | 41 s |
| Design, first run | 39 | 12 | 24.3k | 120 s |
| Design, after `mode=designs` took several spreads and the skill set a limit | 31 | 10 | 19.1k | 83 s |
| Check: 5 faults and 5 wishes with their fixes, nothing changed | 12 | 7 | 13.7k | 58 s |

- Rules kept: exactly 12 leaves, no words, no title spread, nothing rejected, a stop at the end of each part.
- Design stays above the 15k aim (`budget_tests`' replay of one round: 11.5k): Claude made two to three rounds of repairs. Most of it is pictures.
- Upright photos in flat frames are the most common fault in both designs; the check found them.

## Limits
- PixAlbum finds no faces yet (Step 8B): Claude judges eyes and the fold from the sheets, and may miss a small face in a large group.
- Photos Claude looks at are sent to Claude; the skill says so before the first sheet.
- Tried on generated photos only. Whether the picks and leaves are to the owner's taste needs a real shoot.

## Tasks
- [x] 1 Shortlist, ids, close look
- [x] 2 `mode=designs`, `mode=check`, patterns in the designs
- [x] 3 The skill, its tests, `skill:sync`
- [x] 4 Live runs, tokens counted
- [ ] 5 Owner: a real shoot, and which picks and leaves are wrong

Later parts, when asked: **client changes** (comments from a proof into edits), **learn an album** (a sample PDF into new designs), **cover and social posts**. Also: blueprints for baptism, naming day and the other functions in Auto Build (no tokens at all), and a button in Settings that installs the skill.
