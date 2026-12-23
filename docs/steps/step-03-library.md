# Step 3 — Photo library & import

Goal: import a full wedding (2,000–5,000 photos), browse it smoothly, and rate, flag and label from the keyboard. Claude Code gets a first MCP skeleton.
Done when: 2,000 × 24 MP JPEGs show first thumbnails in < 3 s and all previews in < 2 min (8-core CPU), grid scrolling stays at 60 fps, and the project reopens instantly. Size: L.

## Decisions
- **Benchmark** on the owner's real shoot folder (read-only); path requested at increment 9.
- **HEIC deferred**: import counts HEIC/RAW as "not supported yet"; HEIC returns as an optional add-on (libheif, LGPL DLL) around Step 12.
- **JPEG decode is pure Rust** (`image` → zune-jpeg): no NASM/CMake on dev machines or CI. Export (Step 6) may revisit libjpeg-turbo for 4:4:4 encoding.
- **Colour management is pure Rust** (moxcms, which `image` already uses) instead of lcms2: no C build. Previews are shrunk first, then turned upright and converted from the embedded ICC profile to sRGB.
- **Originals are read-only.** XMP write-back writes only sidecar `.xmp` files, only when the setting is on (off by default).
- **XMP write-back** is one app-wide setting (`settings.json` in the app config folder), not per project. It changes only `xmp:Rating` and `xmp:Label` in an existing `<stem>.xmp` / `<name>.xmp` (any case), or creates `<stem>.xmp`; other XMP is kept byte-for-byte where possible, a file it cannot parse is left alone. A reject is written as Rating -1 (the Lightroom/Bridge convention); picks are not written, because XMP has no standard pick flag. Writes are atomic (temp file + rename) on one background thread that keeps only the latest marks per photo; failures show in the status bar, the catalog keeps the marks.
- **Undo** keeps 100 steps per open project in `album-library` (`MarkHistory`), cleared on project open/close; MCP marks will join the same history. Every change, including undo, sends `MarksChangedEvent`, and the UI applies it, so marks made elsewhere show up too.
- **Project bundle:** `<name>.pxa/` folder with `project.json` + `catalog.sqlite` (WAL). Previews live in the app cache, keyed by fingerprint, safe to delete.
- **Fingerprint:** file size + BLAKE3 of the first 128 KB and last 64 KB. Used for duplicates, cache keys and relinking.
- **One filter language** (`rating>=3 and flag:pick and camera:"Z 6"`), parsed in Rust to parameterised SQL; the UI filter chips and MCP `photos where=` both use it.
- **Errors:** each crate has its own `thiserror` enum converting into `album_core::Error` (the single IPC error).
- **Release builds unwind on panic** (was `panic = "abort"`): the worker pool catches a panic from one bad photo and carries on instead of closing the app.
- **Project location:** the default is `Documents\PixAlbum` unless Documents is cloud-synced (OneDrive, Dropbox…), then `<home>\PixAlbum`; picking a synced folder shows a warning, because sync clients can corrupt an open SQLite database.
- **Crates:** `album-catalog` (DB, bundle, queries, filter), `album-imaging` (formats, metadata, decode, colour, previews), `album-jobs` (priority queue, progress, cancel), `album-library` (import, previews, marking + undo, time sync, relink, filename lists), `album-mcp` (rmcp server).

## Increments (each ends green)
0. Docs: this file; Step 2 ✅ in ACTION_PLAN; system-design diagram.
1. **Catalog + projects:** schema + migrations, `Project::create/open`, recent projects; commands `project_create/open/recent/close`; Library start view (new/open/recent) with the dialog plugin.
2. **Jobs:** worker pool (`min(cores-1, 6)`), priority queue, cancel tokens, throttled progress → `JobProgress` event; resume from `photos.preview_state`.
3. **Import:** walk → filter → head/tail read → fingerprint, EXIF, XMP (embedded + sidecar), EXIF thumbnail → batched inserts → `LibraryChanged`; summary (added, duplicates, unsupported, failed).
4. **Previews + `pxa://`:** decode → orientation → ICC→sRGB → 2048 px preview + 256 px thumb; protocol with immutable caching; visible-first priority; strict CSP; preview benchmark example.
5. **Library UI:** columnar `photos_list`, virtual grid, loupe, compare 2–4 up, filmstrip, sort and filter chips.
6. **Marking:** 0–5, P/X/U, 6–9 on the selection; undo/redo (100); palette commands; optional XMP sidecar write-back.
7. **Time sync, relink, client list:** per-camera offsets; missing-file check + folder relink; "select from filename list".
8. **MCP skeleton:** `status`, `photos`, `mark` over Streamable HTTP (127.0.0.1, random port, bearer token); "Connect Claude Code" in Settings; snapshot + size-budget tests.
9. **Performance pass** on the owner's shoot; record numbers below.

## Tasks
- [x] 0 Docs
- [x] 1 Catalog + projects: `album-catalog` (schema v1, WAL, migrations, `.pxa` bundle, recent list), 7 project commands, dialog plugin, Library start view, New Project dialog, palette Project group, Ctrl+N/Ctrl+O, window title, status bar. Extras: default location avoids cloud-synced Documents (warning if chosen), manifest/recent files tolerate a UTF-8 BOM.
- [x] 2 Jobs: `album-jobs` with no new dependencies. `Pool<K>`: keyed tasks (queued once), 4 priorities, `set_visible` raises on-screen photos and restores the previous ones, `cancel_group`, panics caught. `Jobs`: progress throttled to 10/s (start and end always sent, in order), cancel, failed-if-dropped, last 20 kept. App: `JobProgressEvent`, `jobs_list`, `job_cancel`; the status bar shows the current job with Cancel. Re-queue on open is wired with the previews in increment 4.
- [x] 3 Import: `album-imaging` (format sniffing by content, BLAKE3 fingerprint from one head+tail read, SOF walker for JPEG size, EXIF via kamadak-exif, XMP via quick-xml with the sidecar winning, test-photo kit) and `album-library::import` (std walker instead of walkdir: skips hidden, system and `.pxa` folders; 4 reader threads, writes in file order, batches of 200 or 500 ms; duplicates by fingerprint or folder+name; HEIC/RAW counted as "not supported yet"; EXIF thumbnail cached, `preview_state` 1). `Jobs::try_start` keeps imports one at a time; jobs are cancelled on project close/switch. App: `import_start`, `LibraryChangedEvent`; Library home with Import photos, "Include subfolders", live photo count; palette "Import photos". Tests check the originals are byte-for-byte unchanged.
- [x] 4 Previews + `pxa://`: `album_imaging::render` (decode → shrink with SIMD Lanczos → upright → ICC to sRGB via moxcms → 2048 px preview q85 + 256 px thumb q80). `album_library::Previews` runs on the shared pool (6 threads), one pass per open project, starts with the first import batch and on project open (no job shown when nothing is pending), batches catalog updates, reuses cached images keyed by fingerprint, skips unreadable photos after one try. `pxa` protocol serves `/t`, `/p`, `/e` with stand-ins while images are pending; strict CSP; `thumbs_prioritize`; `PreviewsReadyEvent`; TS `pxaUrl`. Benchmarks: `preview_bench`, `import_bench` (dev and release ≈ 21 photos/s on 12–24 MP test JPEGs). Images on screen are checked with the grid in increment 5.
- [x] 5 Library UI: filter language in `album-catalog` (`and`/`or`/`not`/brackets; rating, flag, label, camera, keyword, name globs, date, time of day with midnight wrap, missing; AI fields answer "later version"; values always bound as SQL parameters) shared with MCP later. `photos_list` returns columns (ids, upright aspect, rating, flag, label, preview state) sorted by time, name, rating or import order; `photo_details` for the loupe. UI with `@tanstack/react-virtual`: grid of square cells stretched to the width (size slider), label dot, stars, flag, rejects dimmed; click/Ctrl/Shift and arrow selection (Up/Down by row, Home/End, Ctrl+A, Esc); loupe (Space/Enter) with 2048 px preview over the cached thumbnail, details panel (I) and filmstrip; compare 2–4 up (C); toolbar with star, flag and label chips, filter box showing the parser's message, sort and direction; list refreshes during imports (≤ 1.7/s) and thumbnails swap in on `PreviewsReadyEvent`; on-screen photos are sent to `thumbs_prioritize`. User-facing error codes now reach the UI without the "invalid input:" prefix. Checked in the app on 48 test photos (12 upright, 9 XMP sidecars); originals unchanged.
- [x] 6 Marking: `photos_mark(ids, set)` (rating, flag, label; "none" clears a label) records one undo step per change with a plain message ("Rated 3 photos 4 stars"); `marks_undo` / `marks_redo`; `MarksChangedEvent` updates the grid's columns and lists again when the filter or a rating sort depends on marks, with the selection and focus kept on the nearest listed photo. Keys: 0–5, 6–9 (red/yellow/green/blue, toggle off when all targets have it), P/X/U, Shift = mark and move on, Ctrl+Z, Ctrl+Shift+Z / Ctrl+Y; targets are the selection in the grid, the photo on screen in loupe and compare. Digits are read by key position (any layout), falling back to the character when the input has none. Toast over the photos for each change; palette group Photos with the same actions and "Undo: …" labels. Settings: "Write ratings and labels to XMP sidecar files". Checked in the app on 48 test photos: pick + Shift-advance and the toast; digit keys sent by a test tool carried no key position, which the fallback now covers (unit test); the rest of the key run was cut short because the screen was in use, so undo/redo and labels are covered by tests only. Originals and sidecars unchanged with write-back off.
- [ ] 7 Time sync, relink, client list
- [ ] 8 MCP skeleton
- [ ] 9 Performance pass (numbers recorded)

## Results
_Filled in at increment 9._

## Out of scope (later steps)
HEIC and RAW decoding; AI analysis (Step 8); albums and spreads (Step 4); the full MCP tool set (Step 9).
