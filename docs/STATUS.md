# Status

Current step: **Step 3: Photo library & import**, increments 0–4 of 9 done. Plan: `docs/steps/step-03-library.md`.
Last updated: 2026-12-23

## Done
- Steps 0–2: research, plan, brand, toolchain, Tauri shell (splash, sidebar, palette, settings), CI, installers.
- Step 3 inc. 0–3: catalog, projects, background jobs; import (fingerprint, EXIF, XMP, duplicates, HEIC/RAW counted) with Library home and live photo count.
- Step 3 inc. 4: previews. 2048 px preview + 256 px thumb (upright, sRGB), made on the worker pool from the first import batch and on project open; `pxa://` image protocol; strict CSP. Checked in the app: 60 photos, "Previews ready for 60 photos". ≈ 21 photos/s on test JPEGs. All checks green (66 Rust, 20 JS tests).

## Next
- Step 3 increment 5: Library UI (columnar `photos_list`, virtual grid of `pxa://` thumbnails, loupe, compare, filmstrip, sort and filter chips).

## Blockers / owner actions
- Increment 8 needs your OK to register the PixAlbum MCP server in Claude Code; increment 9 needs a real shoot folder path (read-only).
- App checks of import use `import_bench` to seed scratch projects: the native folder picker can't be driven safely by keystrokes.
- Trademark check for "PixAlbum"; first print labs; business model.
