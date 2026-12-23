# Status

Current step: **Step 3: Photo library & import**, increments 0–5 of 9 done. Plan: `docs/steps/step-03-library.md`.
Last updated: 2026-12-23

## Done
- Steps 0–2: research, plan, brand, toolchain, Tauri shell (splash, sidebar, palette, settings), CI, installers.
- Step 3 inc. 0–4: catalog, projects, jobs, import (fingerprint, EXIF, XMP, duplicates), previews (2048 px + 256 px, sRGB) with the `pxa://` protocol and strict CSP.
- Step 3 inc. 5: Library UI. Filter language in Rust (shared with MCP next), columnar `photos_list`, `photo_details`; virtual grid with size slider, keyboard and mouse selection, loupe with details and filmstrip, compare 2–4 up, toolbar chips, filter box, sort. Checked in the app on 48 test photos. All checks green (81 Rust, 33 JS tests).

## Next
- Step 3 increment 6: marking (0–5, P/X/U, 6–9 labels on the selection; `photos_mark` with 100-step undo; palette commands; optional XMP sidecar write-back, off by default).

## Blockers / owner actions
- Increment 8 needs your OK to register the PixAlbum MCP server in Claude Code; increment 9 needs a real shoot folder path (read-only).
- Known gap (inc. 7): a preview cache deleted by hand is not remade until the catalog's preview state is reset.
- Trademark check for "PixAlbum"; first print labs; business model.
