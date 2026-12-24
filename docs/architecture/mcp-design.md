# MCP design: Claude Code ⇄ album app

Goal: Claude Code can cull, design, review and export albums through a handful of tools, while the app does all pixel work locally. Target: a full "design an album" session in ≤ 15 tool calls and < 30k tokens.

## Token rules (apply to every tool)
1. **Few, coarse tools.** 12 tools with one-line descriptions. Details (filter syntax, edit ops) live in MCP resources that Claude reads only when needed.
2. **Short IDs, not paths or blobs:** `p0412` (photo), `s07` (spread), `c3` (chapter), `f1` (person).
3. **Compact text tables, not pretty JSON.** Every list takes `fields`, `limit` (default 50, max 200) and `cursor`.
4. **Summary first:** counts and the top problems; details only on request.
5. **Batch everything:** `mark` and `edit` take many targets or operations in one call.
6. **Images only on demand** via `view`: one contact sheet per call, 1024 px wide by default (≈ 1k tokens), 1568 px max.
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
| `analyze` | Run selection AI on all / new / given photos | `scope`, `checks[]` | job id, then ~300-token summary |
| `photos` | Query photos with a filter | `where`, `fields[]`, `sort`, `limit`, `cursor` | ~10 tokens per row |
| `mark` | Pick / reject / rate / label / tag / assign person | `ids[]` or `where`, `set{}` | changed count |
| `people` | Face clusters: list / name / merge / VIP | `action`, … | ~200 |
| `story` | Chapters: detect / list / set | `action`, … | ~200 |
| `build` | Auto-design an album or a spread range | `preset`, `style`, `spreads`, `density`, `include[]`, `vip_min`, `seed` | ~15 tokens per spread |
| `edit` | Batch spread operations | `ops[]` | applied/failed, ~100 |
| `view` | Text outline, or one contact-sheet image | `spreads` or `photos`, `mode`, `width` | ≤ 1 image |
| `deliver` | Preflight or export with the album's saved export settings (proofs later) | `action`, `album`, `range`, `dest` | issues table or job id, ≤ 400 tokens |

## Resources (read only when needed)
- `pixalbum://help/filter`: filter syntax, e.g. `rating>=3 and faces>=2 and moment:ceremony and not dup and person:bride and time:16:00..18:30`
- `pixalbum://help/ops`: edit operations: `swap`, `place`, `remove`, `layout` (next / prev / template id), `text`, `background`, `style`, `move_spread`, `add_spread`, `delete_spread` (needs confirm), `crop`, `undo`
- `pixalbum://brief`: the stored creative brief

## Output examples
```
> photos where="moment:ceremony and score>0.8" fields=id,time,score,faces limit=5
id|time|score|faces
p0412|10:41|0.93|2
p0415|10:41|0.88|2
p0431|10:45|0.86|3
p0502|10:58|0.84|1
p0517|11:02|0.81|4
5 of 37 · next=c5
```
```
> build preset=12x36-sheet style=royal-heritage spreads=30
album a1 · 12×36 sheet · 30 spreads · 186 photos · royal-heritage
s01 title p0012*
s02 getting-ready p0101 p0107 p0115 [L PP]
…
warn 2: s07 p0233 212ppi<300 · s19 face in gutter p0901
```

## Prompts (appear as slash commands in Claude Code)
- `design_album(event, style?, spreads?)`: status → story → people → build → view → fix → preflight.
- `review_album(album?)`: critique pacing, coverage, consistency and preflight; propose edits.
- `cull_shoot(target_count?)`: analyze, explain the buckets, propose picks.

## Target budget for one "design an album" session
| Step | Calls | Tokens |
|---|---|---|
| status + open project | 2 | 400 |
| analyze (+ wait) | 2 | 600 |
| story + people | 2 | 800 |
| build | 1 | 700 |
| view (2 contact sheets) | 2 | 2,000 |
| edit (batched) | 2 | 400 |
| preflight + export | 2 | 500 |
| Tool definitions (12 compact tools) | — | ~1,500 |
| **Total** | **~13** | **~7k + Claude's own reasoning** |

## Implementation notes
- The `rmcp` server runs inside the app process. Tools are thin wrappers over core APIs; no business logic lives in the MCP layer.
- Contract tests: every tool's response on fixture projects is snapshot-tested (`insta`) and its size is checked against its budget (≈ characters / 4).
- Tool definitions count too: four tools (status, photos, mark, deliver) take about 645 tokens, mostly schema; with build, edit and view (Step 7) the budget is about 1,150.
- Progress notifications where the client supports them; otherwise `status` long-polls.
- Tool schemas are versioned: deprecate, never break.
- Every change made through MCP shows up live in the UI and lands in the undo history.
