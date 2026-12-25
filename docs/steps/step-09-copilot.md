# Step 9 — Claude Code co-pilot

Goal: "Design a 30-spread album for this wedding, royal style, focus on family" works end to end from Claude Code, and Claude can also change single spreads creatively on request ("make spread 5 dramatic: one big photo on black, a gold script title"). Part of the MVP (owner, 2026-12-24).
Done when: the scripted brief finishes in ≤ 15 tool calls and < 30k tokens (measured as below), and the owner sees every change live and can undo it. Size: M.

## Decisions
- **MVP scope** (owner, 2026-12-24): Claude Code over MCP is the only client; no sign-in, no stdio mode, no cloud. `project`, `import`, `analyze`, `people`, `story`, `cull_shoot` and `pixalbum://brief` wait for Step 8 or after the MVP.
- **"Focus on family" without faces:** faces come in Step 8. Until then Claude finds people through what the photographer already set in Lightroom and import reads from XMP: keywords (`keyword:family`), stars, colour labels and picks. The brief's fixture shoot carries such sidecars.
- **No new dependencies:** prompts come with `rmcp` 3.17 (already used); the free-space finder is pure Rust in `album-layout`.
- **What "< 30k tokens" counts:** what PixAlbum adds to the session, i.e. its tool definitions, the prompt text, every tool result (an image as width × height / 750), and Claude's own output. Claude Code's own system prompt and tools are not counted, because PixAlbum cannot change them. The full session usage is recorded too, for information.
- **Edits stay batched and all or nothing:** the new ops join `edit` (one undo step, refused as a whole when one op is wrong). Reading stays in `view`.

## Creative spread ops (`album-library` `design_ops.rs`, `design.rs`)
New ops, in `OPS_HELP` and `pixalbum://help/ops`; spreads by position, photos by id, as now:
```
photos s3 p12 p40 p41    spread 3 holds exactly these photos, laid out again (others leave it)
hero s3 p12              laid out again with p12 in the largest frame
crop p12 1.6 0.4 0.3     zoom (1-4) and centre (0-1 of the photo); crop p12 auto = smart crop
frames s3 border 0.5 #C9A227 radius 2 shadow soft    the photo frames' look; frames s3 plain; s* = every spread
text s3 "Our day" font="Great Vibes" size=36 color=#C9A227 align=center    its first text box, with a look
text s3 2 "With love"     its second text box (t2 on the sheet)
text s3 add "Est. 2026" at=bottom    a new text box in the largest free space on that side
```
- `view spreads=3 mode=layouts`: the top 8 layouts for the spread's photos, `id · shape · score · main reason`, so Claude can choose `layout s3 <id>` knowingly. The shape is the page notation, e.g. `col(H:2, row(S, S))`.
- Free space (`album-layout`): the largest empty rectangles on a page among its frames and text, inside the safe area; `text … add at=` takes the largest on that side, or says there is no room (try another side or layout).
- Fonts are the bundled families (`assets/fonts/fonts.json`); an unknown one returns the list.

## Contact sheets tuned for Claude (`album-render` `sheet.rs`, `album-mcp` `view.rs`)
- `mode=overview`: smaller spreads with numbers only (no photo tags), so 30 spreads of 12 × 36 fit in two sheets (~3k tokens). This is for judging pacing and variety.
- `mode=sheet` gains labels Claude can act on:
  - the chapter name beside the spread number (`s5 Muhurtham`);
  - text boxes tagged `t1`, `t2` (as `text s3 2 …` counts them);
  - empty frames marked `empty`;
  - photos that preflight would warn about (below 2/3 of the print DPI) tagged in red with their PPI.
- The image limits stay: ≤ 1568 px a side and ≤ 1.15 MP.

## Prompts (Claude Code shows them as `/mcp__pixalbum__…`)
- `design_album(brief, size?, style?, event?, spreads?)`: the efficient path. `status` → choose photos (`photos` / `mark` from the brief: keywords, stars, picks) → `build` → `view` outline and overview → a detail sheet only where a spread looks weak → `edit` in batches → `deliver` preflight → a short summary. It says to stay within 15 calls and to batch.
- `review_album(album?)`: outline, overview and preflight; critique pacing, variety, chapter openers and print problems; propose edits as ops, applied only when asked.
- Each prompt ≤ 400 tokens (tested).

## Budgets
- Every tool, resource and prompt has a size test on the fake host (≈ characters / 4; images by pixels), in one table in `mcp-design.md`.
- A replay test: the scripted brief's expected calls run on the fake host, with ≤ 15 calls and PixAlbum's share ≤ 12k tokens before Claude's own output.

## Increments
0. Docs: this file, the ACTION_PLAN link, mcp-design (ops, modes, prompts, how tokens are counted).
1. Creative ops: `photos`, `hero`, `crop`, `frames`, the `text` look and `text … add` (free space in `album-layout`), `view mode=layouts`. Tests: each op, all or nothing, one undo step, free space never overlaps a frame, help within budget.
2. Sheets: `mode=overview`; chapter names, `t1` tags, `empty`, low-PPI tags. Tests: sizes on all presets, two overview sheets hold 30 spreads of 12 × 36, the tags show where they should.
3. Prompts: `design_album`, `review_album` (`list_prompts` / `get_prompt`); the server instructions mention them in one sentence. Tests: text and size.
4. Budgets: size tests for every tool; the replay of the scripted brief.
5. Check:
   - the fixture shoot: 400 generated photos with XMP sidecars (keywords family, couple, decor; stars; a few picks);
   - a live run of the brief in Claude Code against the dev app (owner approves first, since it uses their Claude usage), with calls and tokens counted from its transcript;
   - one creative single-spread request;
   - the owner watches live and undoes; docs, STATUS, commit.

## Tasks
- [x] 0 Docs: this file, ACTION_PLAN link, mcp-design.
- [x] 1 Creative spread ops and `view mode=layouts`
  - Result: `photos`, `hero`, `crop`, `frames` and `text` (looks, the Nth box, `add` at a side) as edit ops, plus `view spreads=N mode=layouts` (8 rows, ~160 tokens). Live on 80 photos with a 12 × 36 Royal Heritage album: build 122 ms, layouts 37 ms, a 6-op batch on s5 (3 photos, a hero, black, gold borders with a soft shadow, a gold Great Vibes caption over the hero, a crop) in 45 ms, shown live in the editor; Ctrl+Z took the whole batch back; bad fonts, photos, sizes, shadows and duplicates were refused as a whole.
- [x] 2 Contact sheets tuned for Claude
  - Result: `mode=overview` (spreads ≥ 100 px tall, up to 6 columns): a 30-spread 12 × 36 album in two sheets at 1024 px (24 + 6 spreads, 1023 × 1116 and 1023 × 288 px, ~1.9k tokens). `mode=sheet`: chapter names beside the numbers, `t1`/`t2` just before each box's first line, `empty` frames, red `p0002 167ppi` tags; the legend counts the red ones. Tags come from `album_render::spread_tags` (pure, tested); the app passes photo sizes from the catalog. Checked live on 80 photos.
- [x] 3 Prompts
  - Result: `design_album` (~350 tokens with a long brief) and `review_album` (~185) in `album-mcp/src/prompts.rs`, served over `prompts/list` and `prompts/get` and named in the server instructions. `build photos=` also takes a filter (rejects left out), so "focus on family" builds from `keyword:family or flag:pick` instead of re-marking the user's picks. Checked over the dev app's endpoint: both prompts, a build from `name:EVT_00*` (9 photos), a filter with no match and a bad filter refused, no album left behind.
- [x] 4 Budgets and the brief replay
  - Result: `album-mcp/src/budget_tests.rs` over the real endpoint on a 400-photo fake wedding (`FakeHost::shoot`): a ceiling for every reply, resource and prompt (the table in mcp-design.md), and the brief replayed in 10 calls and 7,109 tokens before Claude's output. An edit that changes every spread now lists 8 and names the rest (395 → 126 tokens).
- [x] 5 Check
  - Result: a 400-photo shoot (four events, 3600 × 2400) with XMP sidecars: keywords family (100), couple, decor; stars on 134; green labels on 58; no picks (XMP has no pick flag). The brief ran live in Claude Code (headless `-p`, only PixAlbum's tools) against the dev app, counted from its transcript (PixAlbum's share: tool definitions, prompt, every result, images at w·h/750, and Claude's output):
    - Run 1, `/mcp__pixalbum__design_album` as the `-p` text: 27 calls, 20.1k tokens, $0.48. Claude listed 100 photos unfiltered, viewed every spread as sheets, preflighted three times; the build failed twice (no preset, then `event=wedding`).
    - Fixes: `build` names every wrong id in one reply (`event=wedding` lists the weddings only); the prompt says never list every photo (count with `limit=5`), pass preset and style, event only by id, the overview for every spread, no view after an edit, preflight once (~335 tokens); `view` with no album says `build new=…`.
    - Run 2, the slash command again: 15 calls, 14.7k tokens, $0.28, but Claude did not follow the new wording (200 photos listed, no overview), so in `-p` mode the slash command does not seem to expand the prompt; it also found run 1's album and reviewed it instead.
    - Run 3, the prompt text itself as the `-p` text, no album yet: **15 calls, 9.0k tokens** (session $0.24, 196 s): status, photos family `limit=5`, picks, a failed build (`event=wedding`), one photo sheet, build (`keyword:family or rating>=4`, square-12, royal-heritage, 30 spreads), overview, help/ops, photos, one detail sheet, layouts, a 30-change edit (swaps, chapter titles, eight dense spreads cut to 3–4 family photos), preflight (5 PPI warnings), overview, one text fix. Its summary named the chapters, the changes, the warnings and what it had not checked.
    - Single spread: "make spread 5 dramatic: one big family photo on black with a gold script caption": 8 calls, 3.6k tokens, $0.10 (`photos s5 p0037` left the photo small, so it applied `s1-full-left` from `mode=layouts`). Seen live in the editor; Ctrl+Z took back one batch at a time ("Undone: Made 3 changes"), back to run 3's spread.

## Notes
- `text … add` on full-bleed or hero layouts often has no free band (they fill to the margins): `on=photos` sets the text over the photo there in white or the colour given, with a text shadow, and the no-room reply suggests it.
- A crop is refused only when it lowers the print resolution below half the DPI, so moving the centre of a photo that is already soft still works.
- Red tags follow preflight (below 2/3 of the DPI), not the DPI itself: at the DPI, a photo 1 % short (296 of 300) turned red, which is noise.
- Free space (`album_layout::free_space`) is the largest empty rectangle in one page's safe area, kept a gap from every element; it never crosses the fold.
- Headless runs: pass the `design_album` text (`prompts/get`) as the `-p` text; the slash command did not expand there. In the interactive CLI the slash command is the way.
- Seen in the runs, for later: new chapter titles from `text … add` come out small (Claude enlarged them to 48 pt); one photo by `photos sN` keeps a margin layout, so "one big photo" needs `layout`; Claude guesses `event=wedding` (now one retry).
- Step 8 adds `analyze`, `people`, `story`, faces in crops and the `cull_shoot` prompt; the family focus then uses named people instead of keywords.
- A stored brief (`pixalbum://brief`, token rule 9) needs a field in the album document and a migration; after the MVP.
