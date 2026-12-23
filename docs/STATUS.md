# Status
Current step: **Step 4: Album documents & presets** (not started). Step 3 is done: `docs/steps/step-03-library.md`. Updated 2026-12-23.

## Done
- Steps 0–2: research, plan, brand, toolchain, Tauri shell (splash, sidebar, palette, settings), CI, installers.
- Step 3: catalog, projects, jobs, import, previews (`pxa://`), Library UI, marking with undo/redo and XMP sidecars, camera times, relink, client file-name lists, MCP server (`status`, `photos`, `mark`) with Settings → Claude Code.
- Step 3 performance (2,000 × 24 MP stand-in, release build): first thumbnails 0.7 s after import, all previews 100–114 s, grid scrolling 144 fps idle, reopen 5 ms. Numbers in the step file.

## Next
- Step 4: write `docs/steps/step-04-documents.md` from the plan, then start.
- With the app running, new Claude Code sessions get `status`, `photos`, `mark`: use them instead of reading the database.

## Blockers / owner actions
- Optional: rerun the benchmark on a real shoot (commands in the step file's Results). A faster preview encoder needs a new dependency: owner's call.
- Trademark check for "PixAlbum"; first print labs; business model.
