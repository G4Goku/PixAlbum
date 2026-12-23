# Status

Current step: **Step 3: Photo library & import**, increments 0–2 of 9 done. Plan: `docs/steps/step-03-library.md`.
Last updated: 2026-12-23

## Done
- Steps 0–2: research, plan, brand, toolchain, Tauri shell (splash, sidebar, palette, settings), CI, installers.
- Step 3 inc. 0–1: step file; `album-catalog` (SQLite schema v1, WAL, `.pxa` project bundle, recent list); project commands + dialog plugin; Library start view, New Project dialog, Ctrl+N/O. Checked in the app: open, recent list, close, window title.
- Step 3 inc. 2: `album-jobs` (priority pool with on-screen boost, cancel, throttled job progress → `JobProgressEvent`, status-bar job line). All checks green (28 Rust, 14 JS tests).

## Next
- Step 3 increment 3: import (`album-imaging` metadata + `album-library` import job, batched inserts, summary). Needs plan-mode-sized deps: `image`, `kamadak-exif`, `quick-xml`, `blake3`, `walkdir` (already approved in the Step 3 plan).

## Blockers / owner actions
- Increment 8 needs your OK to register the PixAlbum MCP server in Claude Code; increment 9 needs a real shoot folder path (read-only).
- Optional: GitHub repo so CI runs (no commits yet). Trademark check for "PixAlbum"; first print labs; business model.
