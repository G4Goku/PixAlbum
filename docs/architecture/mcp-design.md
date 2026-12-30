# MCP design: Claude Code ⇄ album app

Goal: Claude Code can cull, design, review and export albums through a handful of tools, while the app does all pixel work locally. Target: a full "design an album" session in ≤ 15 tool calls and < 30k tokens.

## Token rules (apply to every tool)
1. **Few, coarse tools.** 12 tools with one-line descriptions. Details (filter syntax, edit ops) live in MCP resources that Claude reads only when needed.
2. **Short IDs, not paths or blobs:** `p0412` (photo), `s07` (spread), `c3` (chapter), `f1` (person).
3. **Compact text tables, not pretty JSON.** Every list takes `fields`, `limit` (default 50, max 200) and `cursor`.
4. **Summary first:** counts and the top problems; details only on request.
5. **Batch everything:** `mark` and `edit` take many targets or operations in one call.
6. **Images only on demand** via `view`: one contact sheet per call, 1024 px wide by default, 1568 px max, and never over about 1.15 megapixels (what Claude reads without scaling it down; ≈ 1.5k tokens).
7. **Long work is a job:** the call returns a job id at once; `status` long-polls (waits up to 20 s), so Claude does not spin.
8. **Hard caps:** normal responses ≤ 2k tokens; absolute cap 8k (Claude Code warns above 10k). Bigger data is written to a file in the project and the path is returned.
9. **State lives in the app:** the brief, style and decisions are stored in the project, so Claude never has to resend them.
10. **Safe by default:** originals are never touched; deletes need `confirm: true`; every edit is undoable.

## Connecting Claude Code
- **App running (recommended):** Streamable HTTP at `http://127.0.0.1:<port>/mcp` with a bearer token, stateless (JSON replies; an app restart keeps the connection usable). Settings → Claude Code shows a copy-ready command:
  `claude mcp add --transport http --scope user pixalbum http://127.0.0.1:<port>/mcp --header "Authorization: Bearer <token>"`
  The port is chosen once and kept; a new token (Settings) stops the old command from working.
- **Headless / CI:** stdio, `claude mcp add pixalbum -- "<install dir>\pixalbum.exe" mcp`. It bridges to the running app when open; otherwise it runs the core headless.

## Tools
| Tool | Purpose | Key parameters | Target output |
|---|---|---|---|
| `status` | App and project summary; job progress | `job?`, `wait_s?` | ~150 tokens |
| `project` | List / open / create; set brief, style, preset | `action`, … | ~100 |
| `import` | Add folders or files; camera time offsets | `paths[]`, `recursive` | job id |
| ~~`analyze`~~ | Folded into `photos` and `status` (Step 8.3): photos are checked in the background after previews; `status` has a `checked N/M · soft · dark · extra burst shots` line, and `photos` the fields `score`, `issues`, `dup` and `sort=-score` | | |
| `photos` | Query photos with a filter | `where`, `fields[]`, `sort`, `limit`, `cursor` | ~10 tokens per row |
| `mark` | Pick / reject / rate / label / tag / assign person | `ids[]` or `where`, `set{}` | changed count |
| `people` | Face clusters: list / name / merge / VIP | `action`, … | ~200 |
| `story` | Chapters: detect / list / set | `action`, … | ~200 |
| `build` | Auto Build a new album (`new`=name with `preset`, `style`, `event`) or rebuild one (`confirm=true` over photos); `photos` = auto, picks, not_rejected or a filter (`keyword:family or flag:pick`, rejects left out), so a brief's focus needs no change to the user's marks; the app opens it | `album`, `new`, `photos`, `stars`, `pacing`, `spreads`, `blueprint`, `title`, `subtitle`, `seed`, `designs` (auto by event, creative, mixed, simple), `words` (only if the user asks), `confirm` | the outline, ≤ 25 tokens a spread |
| `edit` | Batched spread ops, all or nothing, one undo step; `["undo"]`, `["redo"]`, `["help"]` alone | `album`, `ops[]`, `confirm` (delete) | the message and the touched spreads, ~50 |
| `view` | Text outline, or `mode=sheet`: one JPEG of spreads (numbered, with chapter names; photos tagged with their ids, text boxes `t1`, `t2` as `text sN N` counts them, `empty` frames, and red with their PPI the photos preflight would warn about); `mode=overview`: smaller spreads with numbers only, for pacing (30 spreads of 12 × 36 in two sheets, ~1.9k tokens); `where` = a grid of the photos a filter matches (`spreads` then numbers those photos); `mode=check` (Step 9B): no image, the spreads worth a look and why (a photo over the fold, a crop that shows under 40 %, a photo or a burst twice, the same layout within five spreads, sharp photos on sharp ones); `mode="designs [idea] [words]"` for up to 12 spreads: the album designs with exactly their number of photos (8 for one spread, 3 each for several), unused ones first, with their ideas (`rise`, `quilt`…); those with places for words only with `words`; a `where` sheet of few photos draws them large (4: about 500 px each) for a close look; `mode=layouts` with one spread: up to 8 layouts it could take, best first (`id score shape · reason`, shapes in the template notation, then a key) | `album`, `spreads`, `mode`, `where`, `width` | ≤ 25 tokens a spread, 1 image + a one-line legend, or ≤ 250 for layouts and designs, ≤ 400 for check |
| `deliver` | Preflight or export with the album's saved export settings (proofs later) | `action`, `album`, `range`, `dest` | issues table or job id, ≤ 400 tokens |

## Resources (read only when needed)
- `pixalbum://help/filter`: filter syntax (`album_catalog::FILTER_HELP`), e.g. `rating>=3 and flag:pick and not missing`; photo checks (Step 8A): `score>=70`, `issue[:soft|dark|bright|noisy|none]`, `dup` (extra burst shots), `dup:best`, `burst`, `checked`; photos by id `id:p12,p40`; in `photos` and `view` also `shortlist:250` (`album_library::shortlist`: about that many of the best photos, spread over the day's parts; no rejects, faults or extra burst shots, a wholly faulty part of the day kept; picks and stars always in); `faces`, `moment` and `person` come with Step 8B.
- `pixalbum://help/ops`: edit ops (`album_library::OPS_HELP`), one string each, `sN` = the spread at position N when the op runs: `swap p12 p40`, `replace p12 p55`, `add s3 p55 p56` and `remove p12` (the spread is laid out again), `photos s3 p12 p40` (the spread holds exactly these, taken from other spreads too), `hero s3 p12` (laid out again with p12 in the largest frame), `layout s3 next|prev|best|<id>`, `crop p12 1.6 0.4 0.3` or `crop p12 auto` (a crop that lowers a photo below half the DPI is refused), `frames p12|s3|s* border 0.5 #hex radius 2 shadow soft|strong|none shape rect|oval|circle|arch fade left|right|top|bottom|edges 40|none brush 30|none blend normal|multiply|screen|overlay|soft-light|darken|lighten` or `plain` (resets all of them), `text s3 [N] "…" font=… size=… color=… align=…` (the Nth box, or the look alone restyles it; `""` removes), `text s3 add "…" at=top|bottom|left|right|middle [on=photos]` (a new box in the largest free space on that side, kept clear of photos, or set over the photo there; refused with the sizes when there is no room), `ornament s3 <id> at=… size=… foil=gold|rose-gold|silver|none color=#hex` (art from the catalogue centred in the free space on that side; a wrong id lists the ids) and `ornament s3 clear`, `background s3 [paper|linen|canvas|speckle] #hex`, `move s3 5`, `insert 4`, `delete s3 s5` (needs `confirm`), `style <id>`; `undo`, `redo`, `help` alone. Moving single elements comes later.
- `pixalbum://brief`: the stored creative brief (Step 9 or later)

## Output examples
```
> photos where="checked and not issue and not dup" fields=id,time,score,dup sort=-score limit=5
id|time|score|dup
p0412|10:41|93|best
p0431|10:45|91|
p0502|10:58|90|
p0517|11:02|88|best
p0233|09:12|88|
1-5 of 312 · next=c5
```
```
> build new="Anjali & Rahul" preset=square-12 style=royal-heritage event=wedding-kerala
album 3f2a9c1d Anjali & Rahul · square-12 · royal-heritage · 16 spreads · 80 photos
s1 title "Anjali & Rahul" "20 December 2026"
s2 Getting ready: p0001 p0004 p0007
s3 p0009 p0011 p0012 p0015
…
low ppi: 2 photos below the print dpi (deliver lists them)
Built the album · made and opened in the app; undo takes the build back
```

## Prompts (appear as slash commands in Claude Code)
- `design_album(brief, size?, style?, event?, spreads?)` (Step 9, `prompts.rs`): status → choose photos from the brief (`build photos=<filter>` on keywords, stars, labels, picks; people from Step 8) → build → its outline and the overview → detail sheets where weak → edits in one or two batches → preflight → a short summary, within 15 calls: count a focus with `limit=5`, never list every photo, preset and style always, the event only by id, no view after an edit, preflight once. ~335 tokens with the Step 9 brief.
- `review_album(album?)` (Step 9): outline, overview and preflight; critique pacing, variety, chapter openers, text and print problems; propose edits as ops, applied in one batch only when asked. ~185 tokens.
- Both are served by hand (`list_prompts`, `get_prompt`), as the resources are; the server instructions name them in one sentence.
- `cull_shoot(target_count?)` (Step 8): analyze, explain the buckets, propose picks.
- Each prompt ≤ 400 tokens.

## The `pixalbum` skill (Step 9B)
`skills/pixalbum/` in this repo, copied to `~/.claude/skills/pixalbum` with `pnpm skill:sync`: the studio's judgement for Claude Code, in parts read when needed (`SKILL.md`, then `cull.md`, `design.md` with `patterns.md`, or `check.md`, and one of `events/*.md`). What a rule can decide is in the app, what needs an eye is in the skill. `album-mcp/src/skill_tests.rs` checks that every filter, mode, op, pattern, event, style and size it names exists, and that each file stays small. The prompts stay for people without the skill. Details: [step-09b-skills.md](../steps/step-09b-skills.md).

## Budgets (measured, Step 9.4)
`album-mcp/src/budget_tests.rs` measures over the real JSON-RPC endpoint on a 400-photo fake wedding (keywords family, couple, decor; stars; picks and rejects). Text counts as characters / 4; a sheet counts at the 1.15 MP ceiling (1,533 tokens), whatever its real size. Each reply has a ceiling the test holds:

| What | Measured | Ceiling |
|---|---|---|
| Server instructions | 198 | 250 |
| Tool definitions (7 tools) | 1,148 | 1,150 |
| `pixalbum://help/ops` / `help/filter` | 449 / 128 | 450 / 150 |
| Prompts `design_album` / `review_album` | 335 / 187 | 400 / 400 |
| `status` | 34 | 60 |
| `photos`: 50 rows, default fields / 10 rows, 3 fields | 419 / 35 | 800 / 80 |
| `mark` | 6 | 40 |
| `build`: 30 spreads from 400 photos (the outline) | 460 | 500 |
| `view` outline, 30 spreads | 417 | 500 |
| `view` outline + a client's answers (marks on 31 pages, 5 open comments; Step 11) | 592 | 650 |
| `view mode=layouts` | 241 | 250 |
| `view mode=designs` / `mode=check` | 154 (10 spreads at once 436) / 139 | 250 (650) / 400 |
| `view mode=sheet` or `overview` (image + legend) | ~1,557 | 1,593 |
| `edit`: one spread / every spread (8 shown, the rest by number) | 22 / 126 | 40 / 150 |
| `deliver` preflight: clean / 45 findings (`deliver_tests`) | 24 / ≤ 400 | 60 / 400 |

The brief replayed (`design_album`'s path): instructions, tool definitions and the prompt, then status, photos (family), build (30 spreads, `photos="keyword:family or flag:pick or rating>=4"`), two overview sheets, one detail sheet, layouts for one spread, two edit batches, preflight: **10 calls, 7,109 tokens** before Claude's own output (limits 15 and 12k). The three images are 4.7k of it.

How the Step 9 brief is counted: PixAlbum's share of the session, i.e. its tool definitions, the prompt text, every tool result (an image as width × height / 750) and Claude's own output, < 30k tokens in ≤ 15 calls. Claude Code's own system prompt and tools are left out (PixAlbum cannot change them); the full session usage is recorded beside it.

## Live runs (Step 9.5)
The brief in Claude Code 2.1 (`claude -p`, only PixAlbum's MCP server and tools), a 400-photo shoot with XMP keywords, counted from the stream-json transcript:

| Run | Calls | PixAlbum share | Session |
|---|---|---|---|
| 1: slash command, first prompt | 27 | 20.1k | $0.48, 206 s |
| 3: prompt text, after the fixes | **15** | **9.0k** | $0.24, 196 s |
| Single spread ("spread 5 dramatic") | 8 | 3.6k | $0.10, 20 s |

In `-p` mode the slash command did not seem to expand (run 2 ignored the new wording), so headless runs pass the prompt's text. Run 3 cache reads were 133k and writes 13k: most of the session is Claude Code's own prompt, which PixAlbum cannot change.

## Implementation notes
- The `rmcp` server runs inside the app process. Tools are thin wrappers over core APIs; no business logic lives in the MCP layer.
- Contract tests: every tool's response on fixture projects is snapshot-tested (`insta`) and its size is checked against its budget (≈ characters / 4).
- Tool definitions count too: the seven tools stay within 1,150 tokens (tested). Their schemas leave out `$schema`, number formats and bounds, and `null` in optional types; the tools check values themselves.
- Progress notifications where the client supports them; otherwise `status` long-polls.
- Tool schemas are versioned: deprecate, never break.
- Every change made through MCP shows up live in the UI and lands in the undo history. An album Claude builds or edits is opened in the app first (owner, 2026-12-24): the open one is saved and closed, the Design page shows the new one, and `AlbumChangedEvent` carries each change with "Claude Code: …" in the status line. `view` only reads.
- Contact sheets (`album_render::sheet`): spreads in 1–3 columns, each at least 220 px tall where it can be, drawn as `render_spread` draws them (tested by SSIM); photos fitted whole in squares of about 170 px. Images come from the preview cache only (the 256 px thumbnail for photos drawn that small, else the 2048 px preview), never from the originals. The legend says what the sheet holds and how to ask for the rest (`Wedding spreads 1-8 of 16 · 1024×1120 px · tags are photo ids · more: spreads=9-16`); photos without a cached preview are left blank, queued to be made, and counted in the legend.
- `edit` works every op out on a scratch copy of the album as the ops before it left it, then applies them all as one step; one op that cannot be done changes nothing, and the reply names it (`op 2 "background s9 #000000": No spread 9 …`).
