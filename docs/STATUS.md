# Status

Current step: **Step 3: Photo library & import**, increments 0–8 of 9 done. Plan: `docs/steps/step-03-library.md`.
Last updated: 2026-12-23

## Done
- Steps 0–2: research, plan, brand, toolchain, Tauri shell (splash, sidebar, palette, settings), CI, installers.
- Step 3 inc. 0–6: catalog, projects, jobs, import, previews with `pxa://`, Library UI, marking with undo/redo and optional XMP sidecars.
- Step 3 inc. 7: per-camera time shifts, missing-file check and relink, "select from a list of file names", deleted cache files remade.
- Step 3 inc. 8: MCP server in the app (`album-mcp`: `status`, `photos`, `mark`; 127.0.0.1, bearer token, stateless) and Settings → Claude Code (on/off, command, new token). Checked in the app with scripted calls; marks from Claude Code show live and undo with Ctrl+Z.

## Next
- PixAlbum is added to Claude Code (user scope). With the app running, new sessions get `status`, `photos`, `mark`: use them instead of reading the database.
- Step 3 increment 9: performance pass on a real shoot folder (path needed).
- Try marking by hand once (digits, labels, Ctrl+Z/Ctrl+Y, the XMP setting): the in-app key run was cut short.

## Blockers / owner actions
- A real shoot folder path for increment 9 (read-only).
- Trademark check for "PixAlbum"; first print labs; business model.
