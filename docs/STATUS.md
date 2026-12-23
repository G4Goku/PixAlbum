# Status

Current step: **Step 3: Photo library & import**, increments 0–6 of 9 done. Plan: `docs/steps/step-03-library.md`.
Last updated: 2026-12-23

## Done
- Steps 0–2: research, plan, brand, toolchain, Tauri shell (splash, sidebar, palette, settings), CI, installers.
- Step 3 inc. 0–4: catalog, projects, jobs, import (fingerprint, EXIF, XMP, duplicates), previews (2048 px + 256 px, sRGB) with the `pxa://` protocol and strict CSP.
- Step 3 inc. 5: Library UI. Filter language in Rust (shared with MCP next), columnar `photos_list`, `photo_details`; virtual grid with size slider, keyboard and mouse selection, loupe with details and filmstrip, compare 2–4 up, toolbar chips, filter box, sort. Checked in the app on 48 test photos.
- Step 3 inc. 6: marking. Keys 0–5, 6–9, P/X/U (Shift moves on), 100-step undo/redo in Rust, toast, palette Photos group, optional XMP sidecar write-back (off by default; Rating/Label only, reject = -1). All checks green (99 Rust, 39 JS tests).

## Next
- Step 3 increment 7: per-camera time offsets, missing-file check and relink, "select from filename list", and remaking previews whose cache files were deleted.
- Try marking by hand once (digits, labels, Ctrl+Z/Ctrl+Y, the XMP setting): the in-app key run was cut short.

## Blockers / owner actions
- Increment 8 needs your OK to register the PixAlbum MCP server in Claude Code; increment 9 needs a real shoot folder path (read-only).
- Trademark check for "PixAlbum"; first print labs; business model.
