# Status

Current step: **Step 3: Photo library & import**, increments 0–7 of 9 done. Plan: `docs/steps/step-03-library.md`.
Last updated: 2026-12-23

## Done
- Steps 0–2: research, plan, brand, toolchain, Tauri shell (splash, sidebar, palette, settings), CI, installers.
- Step 3 inc. 0–5: catalog, projects, jobs, import, previews with `pxa://` and strict CSP, Library UI (filter language, virtual grid, loupe, compare).
- Step 3 inc. 6: marking with 100-step undo/redo, toast, palette Photos group, optional XMP sidecar write-back.
- Step 3 inc. 7: per-camera time shifts (dialog + "line up two cameras"), missing-file check and relink by fingerprint, "select from a list of file names", deleted cache files remade. Checked in the app on 46 generated photos; all Rust and 46 JS tests pass, clippy clean.

## Next
- Step 3 increment 8: MCP skeleton (`status`, `photos`, `mark`) and "Connect Claude Code" in Settings.
- Try marking by hand once (digits, labels, Ctrl+Z/Ctrl+Y, the XMP setting): the in-app key run was cut short.

## Blockers / owner actions
- Increment 8 needs your OK to register the PixAlbum MCP server in Claude Code; increment 9 needs a real shoot folder path (read-only).
- Trademark check for "PixAlbum"; first print labs; business model.
