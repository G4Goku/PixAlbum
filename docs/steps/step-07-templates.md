# Step 7 — Templates & Auto Build

Goal: from selected photos to a full first draft in seconds, then refine it with ranked layout suggestions. With Steps 5–6 this is the MVP (M3).
Done when: 400 photos become a 30-spread draft in under 5 s, no photo is placed below half the print DPI, and designers keep at least 70 % of spreads in a blind review (owner, later). Size: XL.

## Decisions
- **MVP scope** (owner, 2026-12-24): the MVP is a local app for designing by hand, with layouts and Auto Build, and with Claude Code over MCP (Step 7, then Step 9, then a local release). Re-flow (increment 6) moves after the MVP.
- **Compact and local first** (owner, 2026-12-24): Step 7 ships without face detection, so the app gains no ONNX Runtime library and no model files. YuNet faces, the faces job and the face preflight warnings move to Step 8 (its model manager downloads models on demand). Crops and scores take face boxes as an input that stays empty until then; face-safe crops (0 faces cut or in the gutter) are checked in Step 8.
- **First six styles** (owner): Minimal Classic, Editorial, Fine Art, Royal Heritage, Modern Bold, Kids & Playful. The other six show as "Coming later" in the wizard; an existing album with one of them uses Minimal Classic tokens.
- **Face test photos** (owner, for Step 8): 2–3 small public-domain group photos (such as NASA crew portraits) in `fixtures/faces/` with hand-labelled boxes; source and licence of each in `licenses.md`.
- **Two new crates:**
  - `album-layout`: templates, geometry, smart crop, scoring, Auto Build, re-flow. Pure Rust, no I/O, deterministic for a seed.
  - `album-ai` (Step 8): face detection behind a `FaceDetector` trait.
- **Layout geometry lives only in Rust.** The UI receives plain elements (photo frames with crops), so neither renderer changes and editor parity is untouched.
- **Faces (Step 8):** YuNet `face_detection_yunet_2023mar.onnx` from OpenCV Zoo.
  - Licence: MIT (the directory's README: "All files in this directory are licensed under MIT License"; LICENSE © 2020 Shiqi Yu).
  - Fixed 640×640 input: the 2048 px preview is letterboxed into it.
  - Runtime: ONNX Runtime through `ort` 2.0.0-rc.15 (ONNX Runtime 1.31), as in ADR-001; CPU only for now.
  - Weights stay out of git (`models/`, `*.onnx` are ignored): `pnpm models:fetch` downloads them with a pinned SHA-256, and Tauri bundles `models/` as a resource, like the fonts.
- **Data as JSON in `assets/`:** `templates/layouts.json`, style tokens in `styles.json`, `blueprints/*.json`.
- **Auto Build's photos:** picks; when there are none, every photo not rejected; optionally only N stars and up.
- **Chapters** come from time gaps. Blueprint chapters map onto them in time order. Matching moments (thali tying, cake cutting) needs Step 8's image model, so in Step 7 blueprints drive chapter titles and order, spread ranges per chapter, the title spread and the default pacing.
- **Edits:** applying a layout is one undoable `Edit::SetLayout { spread, template, frames }` (replaces the photo frames, keeps text and shapes); a full build is one `Edit::ReplaceAll` (ids keep rising).

## Template model (`album-layout`)
- `template.rs`: `Layout { id, scope: page | spread, parts, fold, photos, styles }`. `parts` is one split tree (`Node`: `row`/`col` with weights, slots with a role hero | normal and a bleed none | outer | all, empty space), two page trees, or free-form rects (0–1 of the trim box) for saved spreads and imported packs. Trees are written in a compact notation, such as `row(H!:2, col(S, S))`; spreads refer to page layouts as `@id`, mirrored as `~@id`, or `_` for an empty page.
- `geometry.rs`: a layout → frame rects in mm (spread trim box) for a preset and style. Margins from the style, clamped to the safe area; equal gaps; "outer" bleed slots run into the bleed; two-page spreads put page layouts on each page, and only `fold` spread layouts cross the fold.
- `style.rs`: tokens for the six styles: gap, margin, background (colour or texture), border, corner radius, shadow, title and body fonts, text colour.
- Seed library, 179 layouts in `assets/templates/layouts.json`, hand-written in the notation (shorter than a generator plus curation): 53 page layouts (1–9 photos), 14 spreads across the fold (1–9) and 112 page pairs (1–12). `Library::fitting(preset, style)` gives the ones that suit a spread, placed. `examples/layout_sheet` draws them as wireframes for review. All our own work; no vendor templates.

## Faces (`album-ai`, `album-library`): moved to Step 8
- `album-ai/src/yunet.rs`: letterbox to 640×640, run, decode the stride 8/16/32 heads, NMS. Boxes, 5 landmarks and a score, in the upright photo's 0–1 coordinates.
- Catalog migration `0002_faces.sql`: `faces (photo_id, x, y, w, h, score, landmarks)` and `photos.faces_state`.
- `album-library/src/faces.rs`: `JobKind::Faces` after previews, on the cached 2048 px preview (never the original); resumable, cancellable; modelled on `previews.rs`.
- Filter `faces>=N`; MCP `photos` field `faces`.
- Preflight: warnings for a face in the gutter and a face cut by its frame.

## Smart crop and scoring (`album-layout`)
- `crop.rs`: the `Crop { cx, cy, zoom }` that fills a frame. With face boxes (from Step 8) every face plus headroom stays inside the visible area, centred on the faces, and faces it could not keep are reported; without them, the centre with a slight lift toward the upper third. Frames are always filled (zoom 1); only the centre moves. The placement steps are those of `album_render::photo_placement`, kept as a small copy tested on the same `fixtures/render/crop-cases.json`, so `album-layout` stays free of Skia.
- `score.rs`, each term with a reason for the UI and MCP: crop loss, faces cut, faces in the gutter band (`fold_x` ± `gutter_mm`), effective PPI below the preset DPI (below ½ rules the candidate out), left/right balance, orientation fit to the signature, variety against neighbouring spreads.

## Auto Build (`album-layout/src/build.rs`)
1. Sort by `taken_ms`; chapters at large time gaps (adaptive to the shoot's median gap; tiny chapters merged). A blueprint gives titles and spread ranges, in order.
2. Spreads per chapter from the pacing (airy 2–3, balanced 4–6, dense 7–10 photos a spread) or fitted to a requested count.
3. About one hero spread per chapter from the top-rated, high-PPI landscapes (full-spread or hero layout).
4. Group in time order, mixing orientations to match layout signatures.
5. Best-scoring layout per spread, with variety; smart crops.
6. A title spread first: text from the blueprint (`{bride} & {groom}`) or the album name, in the style's fonts.

Result: an `Album` and warnings (low PPI). Every included photo is used once; the same seed gives the same album.

## Re-flow (`album-layout/src/reflow.rs`), after the MVP (done)
"Copy at another size…" makes a new album from an existing one with another preset (parent albums, mini books). Each spread keeps its photos, text and background; the same template when it fits the new aspect, else the best-scoring one; crops redone; text boxes scaled to the new pages.

## App, UI and MCP
- Tauri commands: `layout_suggest(spread, count?)`, `layout_apply(spread, layout, count?)`, `layout_save(spread)`, `layout_remove(id)` (done in 7.3), `album_build(options)`, `album_reflow(id, preset, name?)`; template packs (`templates_import` / `templates_export`) later.
- Editor suggestions panel (right-panel tab): ranked layouts for the spread's photos as small wireframes with thumbnails and a reason line; click to apply; Shuffle; "Save as layout" (app data `layouts.json`, shared by all projects). Later: packs as JSON files through the native dialog (never driven in tests).
- Auto Build dialog, from the New album wizard ("Start empty" or "Auto Build") and the palette ("Auto Build album", "Rebuild spreads…"): photos, pacing, spread count (auto or a number), blueprint (from the event), title names; a preview of chapters and counts; one undoable step.
- MCP, thin wrappers with `insta` snapshots and token budgets:
  - `build` (`album?`, `preset`, `style`, `spreads`, `density`, `include`, `seed`): an outline of about 15 tokens a spread, plus warnings.
  - `edit` (`ops[]`: swap, place, remove, layout next/prev/id, text, background, style, move/add spread, delete spread with confirm, crop, undo); op syntax in `pixalbum://help/ops`.
  - `view`: a text outline, or one contact sheet (1024 px default, 1568 max) drawn with `album_render::draw_spread` from previews.
  - All tool definitions together ≤ about 1,150 tokens.

## Increments (each ends green)
0. Docs: this file, ACTION_PLAN link, licences, system-design §2, mcp-design.
1. Template model: `album-layout` template, geometry, style; tokens; seed library and review sheet. Tests: rects inside trim + bleed, no overlaps, gaps equal the style gap, signatures match slot aspects, only `spans_fold` layouts cross the fold, every seed layout parses.
2. Smart crop and scoring: `crop.rs`, `score.rs`. Tests on synthetic face boxes (a face is never cut when the frame's aspect allows it, ready for Step 8) and the crop cases.
3. Suggestions panel: `layout_suggest` / `layout_apply`, `Edit::SetLayout` with undo, panel, Shuffle, save as layout. Packs later (compact first).
4. Auto Build core: `build.rs`, `examples/build_bench` (400 synthetic photos → 30 spreads, timed). Tests: determinism, every photo used once, chapter order, PPI floor across seeds × presets × styles; with synthetic face boxes, 0 faces cut or in the gutter.
5. Blueprints and Auto Build UI: 4 blueprints (Kerala Hindu, North Indian, Christian wedding, kids' birthday), dialog, wizard step, palette commands, title spread.
6. Re-flow: after the MVP (`reflow.rs`, "Copy at another size…"; tests: photos and text kept).
7. MCP `build`, `edit`, `view` with the ops resource, snapshots and budgets.
8. Check: walkthrough on a scratch project (a generated 400-photo shoot), bench, docs, STATUS, commit. Owner: blind review sheet; blueprints checked with photographers.

## Tasks
- [x] 0 Docs: this file, ACTION_PLAN link, system-design §2, mcp-design (tool-definition budget). licenses.md: YuNet confirmed MIT and chosen; ort, ONNX Runtime and the fixture photos are recorded in Step 8, when they are added and checked with `cargo metadata`.
- [x] 1 Template model and seed library: `crates/album-layout` (template + notation, geometry, style, library), tokens for the six styles in `assets/styles.json` (lengths for a 12 in page side, scaled 0.6–1.3 with the page), 153 seed layouts, review sheet `examples/layout_sheet`. 26 tests, among them every placed layout on all 21 presets × 6 styles: inside the bleed box, no overlaps, gaps ≥ the style gap, unbled slots inside the safe area and out of the gutter, fold crossing only and always in `fold` layouts; every preset × style has a layout for each photo count up to twice its photos a page (at least 3 for 1–10 in Editorial). Sheets looked at for 12 × 36 Editorial and 12 × 15 Minimal Classic.
- [x] 2 Smart crop and scoring: `crop.rs` (fill the frame at zoom 1, move only the centre; faces with headroom kept inside the frame's safe part and out of the gutter where the shape allows; else centred, lifted toward the top of tall photos) and `score.rs` (`rank`: photos assigned to slots, heroes to picks and stars, the rest by shape; each point off has a reason: crop, faces cut, faces in the gutter, PPI, balance, shape, repeat, bleed; below ½ DPI ruled out). 13 new tests, among them placement matching both renderers on `crop-cases.json` and a 3,000-case property test: a face is never cut when the frame has room for it. Probe on 12 × 36: wide photos take wide slots, portraits pair on a page, reasons read plainly.
- [x] 3 Suggestions panel: `Edit::SetLayout` (album-doc, one undo step; new frames take fresh ids, the layout id is recorded on the spread); `layout_photos` (album-catalog: upright size, stars, pick); `album-layout` `spread.rs` (the unlocked photo frames a layout replaces, `arrange` keeping text, shapes, locked frames and the frames' look, a spread as a free-form saved layout) and `Library::with`; `album-library` `layouts.rs` + `saved_layouts.rs`; commands `layout_suggest` / `layout_apply` / `layout_save` / `layout_remove`; editor right panel with Arrange | Layouts tabs: up to 24 ranked cards (8 at a time, Shuffle), photos drawn where they land, the reason that costs most, the layout in use marked, a frame-count stepper on empty spreads, Save as layout, × on saved ones; palette "Show layouts" and "Save spread as layout". 14 new Rust tests and 10 UI tests. Walkthrough on a scratch project (12 × 36 sheet): suggestions for 5 photos, apply then Ctrl+Z exact with the title text kept, a spread of 1 photo + 1 empty frame, 5 frames laid out on an empty spread, save and remove a layout from the button and the palette; fixed during it: one card a row on spreads wider than 2:1, reasons wrap to two lines, and empty frames get no crop or PPI reasons. App data restored, originals unchanged.
- [x] 4 Auto Build core and bench: `chapters.rs` (time order, breaks at gaps of at least max(20 min, 12 × the median gap), chapters under 6 photos joined across the smaller gap, spreads per chapter from the pacing or a requested count given to the fullest chapters), `planner.rs` (what a spread holds, photos too small to print, the chapter hero, runs of photos within 2 of the even size moved one photo at a time while the scores rise, a seeded pick among layouts within 2 points of the best), `build.rs` (`build(base, photos, options, library) -> Build { album, chapters, spreads, left_out, low_ppi }`). Owner decisions: a requested count that cannot hold every photo within the style's per-page limit leaves out the lowest-rated (not picked, fewest stars) and lists them; a hero spread opens its chapter. 14 new tests: same seed same album, another seed a variation; every photo placed once or left out; chapters in time order with the hero first; no photo below ½ DPI on all 21 presets × 6 styles (and 3 seeds on two presets); synthetic faces: 0 cut, 0 in the gutter on three presets; refusals. Bench (`examples/build_bench`, release): 400 photos to 30 spreads on 12 × 36 Editorial in 2 ms (360 placed, 40 left out, lowest PPI 217); by the pacing 400 photos make 80 spreads in 12 ms with none left out; 3,000 photos in 11 ms.
- [x] 5 Blueprints and Auto Build UI:
  - Blueprints: four in `assets/blueprints/` (Kerala Hindu, North Indian and Christian weddings, kids' birthday: chapter titles with spread ranges, title fields, pacing), read by `album-layout` `blueprint.rs`.
  - Chapters: `Chapters::fit` joins at the smallest gaps or splits at the largest (3 photos a side) to the blueprint's count; names are spread from first to last when the shoot has fewer parts.
  - Title spread (`title.rs`): the title in the style's title font, centred on the right page, with a line under it (the first photo's day by default). A requested count includes it.
  - Glue: `album-catalog` `build_photos` (filter language, upright, by time) and `format_day`; `album-library` `auto_build.rs` (picks, else not rejected; stars; never missing files; `Edit::ReplaceAll` as one undo step, "Built the album" or "Rebuilt the spreads").
  - Commands: `build_blueprints`, `album_build_preview` (open album or the wizard's draft), `album_build`.
  - UI: the New album wizard's 4th step (Empty spreads, or Auto Build with the same form and a live preview), the Auto Build dialog (button in the album view, palette "Auto Build album…" or "Rebuild spreads…"), with the preview of chapters, spreads and what is left out.
  - Tests: 14 new Rust tests and 9 UI tests.
  - Walkthrough on a scratch project (80 photos with EXIF times in three events, 12 × 12 Royal Heritage, Kerala blueprint). The wizard previewed 80 photos → 16 spreads in 6 chapters. The album came out as previewed: title "Anjali & Rahul" / "20 December 2026" in Playfair Display and Lora, every photo placed once, the blueprint's six chapters, heroes opening them, one undo step. In the editor the title spread draws in the style's fonts. Ctrl+Z gave back the one-spread album, redo the build. The palette's "Rebuild spreads…" made a variation as a second undo step, keeping the title. App data restored, originals unchanged.
  - Fixed during it: chapter names cut off in the preview; the album name running under the header buttons; textured and gradient backgrounds showing white in the spread grid; a rebuild with the names left empty replaced the title with the album name (it now keeps the title spread's text and says so).
- [x] 6 Re-flow (after the MVP, 2026-12-25):
  - `album-layout` `reflow.rs`: text boxes, shapes and locked frames scaled to the new spread (text size by the smaller factor); the unlocked photo frames keep their layout, with each photo in its place (`score_with`), when it scores within 5 points of the best layout for the new size, else take the best; the old crop is kept where the frame's shape is the same; frames no layout takes are scaled. Background, chapters and ids kept, new frames take fresh ids.
  - `album-doc` `AlbumStore::add` (a copy as its own album); `album-library` `reflow.rs` (`reflow_album`: photo sizes from the catalog, saved layouts too, the same size refused, the name "<album>, <size>"); command `album_reflow` opens the copy with "Copied at …: N spreads kept their layout, N took another, N scaled to fit" and the photos below the print resolution.
  - UI: "Copy at another size" dialog (the wizard's size picker, the album's own size dimmed; the copy's name), from a copy button on each album card and the palette's "Copy album at another size…"; a Help line.
  - Tests: 7 new Rust tests (same shape keeps every layout and crop; 12 × 36 → 12 × 12 keeps photos and words; 30 frames scaled, empty spreads stay empty; the store, the library glue, the message) and 6 UI tests.
  - Live on a scratch sample (9 spreads, 12 × 12): 8 × 8 copy (7 kept, 1 changed, 12 ms, preflight clean) and 12 × 36 sheet copy (2 kept, 6 changed, 45 ms; every spread holds the same photos, title and chapters; 4 low-PPI warnings for the small sample photos in bigger frames); the original unchanged. A click on "Make the copy" that seemed lost was the test window reaching under the taskbar, not the app. App data restored.
- [x] 7 MCP build, edit, view (two commits):
  - [x] (a) build, edit, outline view and live UI.
    - `album-library`: `design_ops.rs` (op syntax, `OPS_HELP`) and `design.rs` + `design_photos.rs` (`design_edits`: each op applied to a scratch copy before the next is worked out, all or nothing, one undo step).
    - `album-mcp`: `albums.rs` (album and range picking, shared with `deliver`), `design.rs` (`build`, `edit`), `outline.rs`, `view.rs`. Also the `pixalbum://help/ops` and `help/filter` resources, and lean schemas (no `$schema`, formats or null types), so the seven definitions stay ≤ 1,150 tokens.
    - App: `design.rs` (the Host methods). An album Claude changes is opened first, saving and closing the open one (owner decision). `AlbumChangedEvent` carries the view to the UI, which swaps it in and says "Claude Code: …".
    - Tests: 22 new Rust tests and 4 UI tests.
    - Walkthrough on a scratch project of 80 photos, through the dev app's MCP endpoint:
      - a new album of 16 spreads (~250 tokens);
      - the outline (~200 tokens);
      - batched edits shown live with their toast;
      - Ctrl+Z in the app undid Claude's step;
      - `undo`/`redo`, and refusals for delete without confirm, an unknown photo, a bad op (with the syntax) and a rebuild without confirm;
      - a rebuild with confirm kept the title.
    - Fixed during it: the editor's fallback when its spread is gone recursed until the stack overflowed. After that the window stopped following changes. A rebuild did this every time; in the app, undoing the open spread's creation did it too. The spread is now set before the selection.
    - App data restored, originals unchanged.
  - [x] (b) contact sheets (`view mode=sheet`, `where=`).
    - `album-render` `sheet.rs`: the layout (spreads in 1–3 columns, photos in squares of about 170 px, at most 1568 px a side and 1.15 MP), the spread sheet (numbers, photo id tags), the photo grid, JPEG out.
    - App `sheet.rs`: images from the preview cache (thumbnail or preview by drawn size), fonts as export loads them; photos without a cached preview are queued again, as the Library grid does.
    - `view`: `mode=sheet`, `where`, `width`; image content plus a one-line legend (what it holds, `more: spreads=…`, previews still coming). Definitions still ≤ 1,150 tokens (a few descriptions shortened).
    - Tests: 4 new Rust tests in `album-render` (sizes on all 21 presets, a spread on a sheet matches `render_spread` by SSIM, tags cover small boxes, JPEG) and 2 in `album-mcp`.
    - Walkthrough (80 photos): 16 spreads of 12 × 12 in two sheets of 8 (1024 × 1120, ~350 ms); the photo grid (36 a sheet at 1568, next page by `spreads=37-80`); a 12 × 36 album, 3 a sheet. Previews the app had not made yet came back blank with a note, were queued, and showed on the next call. App data restored, originals unchanged.
- [x] 8 Check:
    - Layout variety: `build_bench` (new 6th argument `uniform` or `mixed`; prints neighbour repeats) found the same layout on neighbouring spreads, up to 29 of 29 on 12 × 12 Editorial with same-size photos. Fixed with 26 more layouts (179 now) and a planner rule: never the spread before's layout while another is within 2 points of the best. Now none on 8 presets × 6 styles × 3 seeds × both shoots (288 builds, slowest 10 ms); a new test covers all 21 presets × 6 styles.
    - Walkthrough on a scratch project of 400 generated photos (4 events × 100, 3600 × 2400), in the dev app through its MCP endpoint:
      - `build` of a new 12 × 36 Royal Heritage album, Kerala wedding, 30 spreads: 115 ms end to end (made, built and opened in the window); 232 photos placed, 168 left out for room, 6 chapters.
      - `deliver` preflight: no problems, so no photo below ⅔ of 300 DPI (none below half).
      - `view`: the outline, and a sheet of spreads 1–3 (1024 × 1101, 283 ms).
      - `edit`: refused as a whole for a photo not in the album and for a 9th photo on a full Royal Heritage spread; then 3 ops as one step, shown live; Ctrl+Z in the app undid Claude's step.
      - The Auto Build dialog on the same album: live preview of 400 photos → 54 spreads by the pacing, 30 when asked; the rebuild took about a second.
    - Fixed during it: the album name cut short in the header ("Check 4…": its padding counted against the heading's width); the editor canvas left a frame grey when the photo's preview was made after the canvas asked for it (the failed load was cleared but nothing redrew; the strip already did). 1 new UI test.
    - App data restored, originals unchanged.
    - Owner, later: the blind review (designers keep ≥ 70 % of spreads) and the blueprints checked with photographers.
- Faces: moved to Step 8 (owner: compact app first).

## Notes
- Step 8 risk: `ort` downloads ONNX Runtime at build time and its linking docs could not be read (the site refused automated fetches). Prove it first there; fallback `tract-onnx` (pure Rust, MIT/Apache-2.0) behind the same trait.
- A page holds at most `maxPerPage` photos of its style (6 at most for now), so page layouts of 7–9 photos wait for the Collage style's tokens. Fold-crossing layouts are left out on press books; Fine Art (bleed 0) never gets a bleeding layout.
- Build output: dev builds keep line numbers only for our crates and no debug info for dependencies (`[profile.dev]` in `Cargo.toml`), which keeps `target/` far smaller; `cargo clean` now and then drops stale copies.
- Biome leaves `assets/templates/layouts.json` alone (one layout a line, easier to review); the Rust tests parse and check it.
- Variety (7.8 check): dense spreads had too few layouts, so a 30-spread album could use one layout on every spread (29 of 29 neighbours on 12 × 12 Editorial with uniform photos); where only two layouts fit, the 8-point cost of a layout two spreads back cancelled the 15-point repeat cost. Now 26 more layouts (hero-below pages; mixed page pairs; 8-, 10- and 12-photo spreads), and the planner never takes the spread before's layout while another is within 2 points of the best. `build_bench` (6th argument `uniform` or `mixed`, prints neighbour repeats): none on 8 presets × 6 styles × 3 seeds × both shoots; a test checks all 21 presets × 6 styles. More 10–12-photo layouts can still come with the Collage style.
- The album grid (All spreads) draws each spread's paper and background only (Step 4's `SpreadShape`), so after an Auto Build it looks empty until a spread is opened. Content thumbnails, as in the editor's strip, are a candidate for Step 9 or the release polish.
- Chapters without moment tags are approximate until Step 8; Story (Step 8) renames, merges and splits them.
