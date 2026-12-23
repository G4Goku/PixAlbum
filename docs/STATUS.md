# Status

Current step: **Step 3: Photo library & import**, increments 0–3 of 9 done. Plan: `docs/steps/step-03-library.md`.
Last updated: 2026-12-23

## Done
- Steps 0–2: research, plan, brand, toolchain, Tauri shell (splash, sidebar, palette, settings), CI, installers.
- Step 3 inc. 0–2: `album-catalog` (SQLite, `.pxa` bundle, recent list), project commands and start view; `album-jobs` (priority pool, throttled job progress, status-bar job line).
- Step 3 inc. 3: import. `album-imaging` (fingerprint, EXIF, XMP + sidecar, embedded thumbnail) and `album-library` (parallel read, batched writes, duplicate skip, HEIC/RAW counted as not supported yet). Library home with Import photos and a live photo count; checked in the app (added, then skipped as duplicates). All checks green (54 Rust, 18 JS tests).

## Next
- Step 3 increment 4: previews (decode → orientation → sRGB → 2048 px preview + 256 px thumb), `pxa://` protocol, strict CSP, re-queue unfinished previews on open.

## Blockers / owner actions
- Increment 8 needs your OK to register the PixAlbum MCP server in Claude Code; increment 9 needs a real shoot folder path (read-only).
- Testing note: the native folder picker can't be driven safely by keystrokes; app checks of import need you to pick the folder, or a test-only path.
- Trademark check for "PixAlbum"; first print labs; business model.
