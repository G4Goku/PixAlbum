# Step 8 — Smart selection

Goal: find the best photos and explain why, fully offline. Split in two (owner, 2026-12-25):
- **8A, now:** pure Rust, no AI models and no runtime, so the installer stays the same size. Technical scores, near-duplicates and bursts with a best shot, a keep score with plain reasons, the Cull page, filters, MCP and Auto Build.
- **8B, later:** faces, eyes, smiles, aesthetics and people. These need models, **downloaded on first use**: the app asks first, checks SHA-256, and keeps them in app data.

Done when (8A):
- on the degradation set, technical rejects reach precision ≥ 0.9 and recall ≥ 0.8;
- bursts are grouped with the sharpest shot as best;
- analysis runs at ≥ 50 photos/s from previews on this machine;
- the Cull page, filters and MCP work, and Auto Build prefers better photos.

Size: L.

## Decisions
- **Source: the cached 2048 px preview, not the original.** One fast JPEG decode, no second decode of the original. The analysis runs in the background after the previews job. It can be cancelled and resumes after a restart (each row stores a `version`).
- **Metrics** (`album_imaging::analysis`, pure Rust with `image`):
  - **Sharpness:** second differences of luminance in four directions, at full size and at quarter size, over the 3 richest of 4 × 4 tiles, with the noise's share taken out.
    - `sharp` is the mean fine energy.
    - `acuity` is the weakest direction's ratio of fine energy to coarse energy. This makes it scale-free, so a calm scene is not taken for a soft one, and a smear in one direction (camera shake) shows.
    - The 8-bit rounding noise (variance 1/12) is the floor. Without it, very soft photos score sharper again.
  - **Exposure:** mean luminance, the 5th and 95th percentiles, and the fractions clipped (≥ 250, ≤ 5).
  - **Noise:** Immerkær's estimate on the flattest 40 % of the photo.
  - **A 64-bit difference hash** (9 × 8 cell means).
- **Judged against the shoot** (`album_imaging::judge`):
  - **soft:** acuity < max(0.06, 0.35 × the shoot's median);
  - **dark:** the 95th percentile < 0.48, mean < 0.12, or > 40 % crushed;
  - **bright:** > 5 % clipped, a washed-out range (top ≥ 0.98 and shadows > 0.2), or mean > 0.77;
  - **noisy:** noise > max(5, 2 × the median);
  - **near-duplicate:** a hash within 12 bits of a photo close in time. 8.2 groups by time.
  - **Keep score (0–100):** 60 % sharpness against the shoot, 25 % exposure, 15 % noise. Soft, dark and bright photos are capped at 45, and the best of a group is the highest score.
- **Suggestions only.** Nothing is picked or rejected by itself. "Reject the N suggested" and "Pick the best N" are buttons, each one undo step in the marks history.
- **Filter words:**
  - `score>=70`;
  - `issue:soft|dark|bright|noisy`, and `issue` for any issue;
  - `dup` (an extra shot in a group) and `dup:best`;
  - `analysed`.
- **MCP stays at seven tools:**
  - `photos` gains the fields `score`, `issues` and `dup`, and `sort=-score`;
  - `status` shows the analysis progress;
  - "auto-pick N" is `photos sort=-score limit=N`, then `mark`;
  - `analyze` is folded into these. `people` and `story` wait for 8B.
- **Test set:**
  - **Generated:** textured scenes with known faults (`degrade`, testkit feature): Gaussian blur, motion blur, exposure in EV, Gaussian noise, shifted and re-framed copies.
  - **Real photos:** `cull_bench -- <folder>` applies the same faults in memory to a folder's JPEGs and writes nothing. Running it on the owner's photos waits for their OK at the time.
- **No new dependencies.** It doesn't touch export or rendering, so no goldens are needed.

## Increments
1. **Metrics:** `analysis`, `judge`, `degrade` and `examples/cull_bench`.
2. **Analysis job and catalog:**
   - migration `0002_analysis.sql`, with one row a photo (metrics, hash, score, issues, group, best, version);
   - `album-library/src/analysis.rs`, a background job after previews (`JobKind::Analysis`, "Checking photos"; generations, batches, cancel);
   - a shoot pass: groups by time and hash, scores and issues;
   - app wiring and `AnalysisReadyEvent`.
3. **Filters, columns, MCP:**
   - the filter words;
   - `PhotoColumns` gains `score`, `issues` and `group`;
   - MCP `photos` gets the fields and the sort, and `status` a line;
   - the budget tests stay under their ceilings.
4. **Cull page:**
   - buckets with counts (all, suggested rejects by reason, extra burst shots, best of each group, not yet checked) over the Library's grid, loupe and compare;
   - reasons on the tiles and in the info panel;
   - "Reject the N suggested" and "Pick the best N";
   - palette and Help entries.
5. **Auto Build uses the scores:**
   - extra burst shots and the lowest scores are left out first;
   - each chapter's hero is its best-scored photo;
   - bench before and after, a live check, docs.

## Tasks
- [x] 1 Metrics
  - **Result:** `album_imaging::analysis` (`measure`, `measure_jpeg`, `hash_distance`), `judge` (`Shoot`, `judge`, `reasons`), `degrade` (testkit) and `examples/cull_bench`. 37 tests pass in the crate:
    - sharpness falls with blur, motion blur included;
    - exposure moves luma and clipping;
    - noise is measured in step (≈ 0.6 σ);
    - near copies stay within 10 bits, other scenes beyond 16;
    - the same input gives the same result.
  - **`cull_bench`:** 40 generated bases × 13 versions (clean, slight blur, ± a little light, light noise, shifted, re-framed; soft 1.5 and 3 px, shake 9 px, −2.5 EV, +2 EV, noise 12), each encoded as a JPEG at quality 85 and decoded at 2048 px:

    | Issue | Precision | Recall |
    |---|---|---|
    | soft | 0.98 | 0.99 |
    | dark | 0.98 | 1.00 |
    | bright | 0.97 | 0.82 |
    | noisy | 1.00 | 1.00 |

    - Near-duplicates: 280/280 copies matched, 0/780 different scenes.
    - Best of each burst is a sharp shot: 40/40.
    - Speed, decode included: 21 photos/s on one thread, 108 on 12.
  - **With 80 bases, bright recall is 0.79.** The misses are dim bases brightened by 2 EV that end up looking normal (mean ~0.6, top ~0.9, nothing clipped). The label is the doubtful part, not the measure.
- [x] 2 Analysis job and catalog
  - Result: migration `0002_analysis.sql` (an `analysis` table, one row a photo: the measures, hash, version, score, issues, `grp` = the id of its burst's best photo); `album_catalog::analysis` (pending, save measures, shoot rows in time order, save verdicts, counts). `album_library::Analysis` measures each cached preview on the shared pool at background priority (after previews, never before them), saves in batches, then the shoot pass (`analysis_shoot.rs`, `judge_shoot`) judges every photo against the shoot, joins near-duplicates taken within 30 s (or within 5 photos in import order when there is no time) into bursts led by the best score, and writes only verdicts that changed. A job, "Checking photos", appears only when there is something to measure; `ANALYSIS_VERSION` re-checks everything when bumped; `AnalysisChangedEvent` tells the UI. The app starts it when a project opens, after each preview batch, after a camera time shift and when files go missing or come back. 12 new tests (rows, bursts and chains, untimed photos, a soft photo, resume, version bump, an unreadable preview).
  - Speed (`import_bench` on the 500 × 24 MP stand-in, 6 threads): previews 27.0 s, then the checks 5.4 s, **93 photos/s**.
  - Not checked live in the app yet: the installed app was open and nothing in the UI reads the checks until 8.3–8.4, so the live check comes with the Cull page.
- [x] 3 Filters, columns, MCP
  - Result: filter words `score>=70` (and ranges), `issue`, `issue:soft|dark|bright|noisy|none` (bare `soft` etc. too), `sharp`, `dup`, `dup:best`, `burst`, `checked`; unchecked photos never match a check word. `PhotoSort::Score` (unchecked last either way; "Keep score" in the Library's sort menu). `PhotoColumns` gains `score` (255 = not checked), `issues`, `group`. MCP `photos` fields `score`, `issues` (`soft dark`), `dup` (`best` / `of p0012`), `sort=-score`; `status` adds `checked 480/500 · soft 12 · … · extra burst shots 40`. Auto-pick N = `photos where="checked and not issue and not dup" sort=-score limit=N`, then `mark`. Budgets: tool definitions 1,143/1,150, instructions 195/250, help/filter 84/150, status 34/60. The live MCP check waits for 8.4 (the installed app was open).
- [x] 4 Cull page
  - Result: the Cull page (`pages/cull/`) is a rail of buckets with counts beside the Library's own toolbar, grid, loupe and compare. The buckets are filters in the 8.3 language (`lib/cull.ts`): Suggested rejects, then Soft, Too dark, Too bright, Noisy and Extra burst shots indented under it, Suggested picks, Bursts, Not checked yet. Action buckets list only unmarked photos (`flag:none`), so they shrink as you work. "Reject these N" rejects exactly the photos shown, and "Pick the best N" picks the highest keep scores among them (ties in list order); each is one undo step through the marks history, with the usual toast. The counts come from one `photos_count` call (`album_catalog::count_matching`). The photo list gained a `scope` (the open bucket's filter, joined before chips and typed words), and it lists again on `AnalysisChangedEvent`. On the Cull page, tiles show a reason chip (Soft, Dark, …), "Best" for a burst's best and the score. The info panel (Library and Cull) shows "Keep score N of 100", the reasons and "Extra shot of a burst: X is better." (`PhotoInfo` score, issues, best). The palette has "Cull: suggested rejects / picks / extra burst shots". Nothing is marked without a click.
  - Live in the dev app on a scratch sample (40 photos): the checks ran after previews (40 in 761 ms, debug); the rail showed 6 too dark and 34 picks; "Reject these 6" emptied the bucket and Ctrl+Z restored it; "Pick the best 5" picked five photos scoring 99 (checked through MCP `photos where="flag:pick" sort=-score`); the loupe's info panel showed "Keep score 45 of 100 · Too dark". The deferred 8.3 MCP checks passed: `status` gives `checked 40/40 · dark 6`, and `photos fields=id,score,issues,dup,flag sort=-score` lists the scores. One fix from the check: an empty bucket hides its action bar instead of showing "Reject these 0".
- [x] 5 Auto Build uses the scores
  - Decision (owner, 2026-12-25): extra burst shots are always left out, even when there is room; each burst keeps its best shot plus any shot picked or starred.
  - Result: `PhotoInfo` gains `keep` (the keep score) and `burst` (the burst's best photo id), read by `build_photos` from the `analysis` table. `album_layout::prefer`: `thin_bursts` (before chapters and pacing; a burst whose best was rejected keeps its best remaining shot) and `worth` = (picked, stars, keep score; unchecked counts as 50). With too little room, the photos least worth keeping go first; each chapter's hero is its wide photo most worth keeping (picks and stars still lead). New `LeftOutWhy::Extra`, counted in `BuildSummary.extras`, the Auto Build preview ("3 extra burst shots left out: the best shot of each burst is in.") and the MCP `build` reply (`left out: … , 3 extra burst shots`). Photos not checked yet build exactly as before. 12 new tests (prefer 6, build 3, catalog, library, MCP).
  - Bench (`build_bench`, 400 photos, the same shoot unculled: no stars or picks, one in ten faulty, bursts of 2–4), without the checks → with them:

    | Spreads | Mean keep placed | Faulty placed | Extra burst shots placed | Heroes at the chapter's top score |
    |---|---|---|---|---|
    | 30 | 73.5 → 76.5 | 31 → 19 | 81 → 0 | 0/0 → 3/3 |
    | 20 | 73.9 → 83.0 | 20 → 0 | 60 → 0 | – |
    | auto | 73.5 → 76.5 | 32 → 19 | 94 → 0 | 1/5 → 5/5 |

    Build time unchanged (3–14 ms). With room to spare, faulty shots are still placed: only a shortage leaves them out (suggestions, not rules).
  - Live in the dev app on a scratch sample (40 photos, 6 dark at 45): MCP `build spreads=4` left out 16, in each chapter the unstarred lowest scores (Reception: the two unstarred dark ones; a 5-star dark photo stays); with the pacing, every photo placed and each hero the chapter's best wide photo by stars, then score. The Auto Build dialog's preview reads the new field. The sample has no bursts: the tests and the bench cover them.
  - 8A done-when met: rejects precision ≥ 0.9 and recall ≥ 0.8 (8.1); bursts grouped with the best shot (8.1–8.2); 93 photos/s (8.2); the Cull page, filters and MCP (8.3–8.4); Auto Build prefers better photos (8.5).

## Notes
- **Bench:** `cargo run --release -p album-imaging --features testkit --example cull_bench -- [folder] [--bases N] [--figures] [--misses]`. `--figures` prints each version's spread of metrics, and `--misses` prints the missed bright and shake shots.
