# Status
Current step: **Step 7: Templates & Auto Build** (`docs/steps/step-07-templates.md`), increments 0–5 and 7 of 8 done (6, re-flow, after the MVP). Updated 2026-12-24.

## Done
- Steps 0–5: research, plan, brand, shell; library, import, previews, marking, MCP; album documents and presets; spread editor with parity renderers (results in the step files).
- Step 6 (`docs/steps/step-06-export.md`): `crates/album-export` (Little CMS profiles, one Lanczos3 resample, banded half-float compositing, JPEG/TIFF/PNG with ICC + DPI, pages, zip, preflight, parallel run with cancel + resume, report); bench 40 × 12 × 36 in in 72.9 s; Export page, palette commands, MCP `deliver`; in-app walkthrough; lab test package (`examples/lab_test`).
- Step 7.0–7.5: `crates/album-layout` (template notation, geometry, tokens for six styles, 153 seed layouts, smart crop, scoring with reasons); the editor's Layouts tab (ranked layouts, one-click apply as one undo step, Shuffle, saved layouts in `layouts.json`); Auto Build (`chapters.rs`, `planner.rs`, `build.rs`; 400 photos to 30 spreads in 2 ms): chapters from time gaps or four event blueprints (`assets/blueprints/`), pacing or a set count, a hero opening each chapter, a title spread; from the New album wizard (4th step), the album view and the palette, with a live preview; one undo step.
- Step 7.7: MCP `build`, `edit` (batched ops, all or nothing, one undo step; syntax in `pixalbum://help/ops`) and `view` (outline, ~12 tokens a spread, or a contact sheet image of spreads or filtered photos, tagged with ids); the app opens the album Claude changes and shows each change live with "Claude Code: …"; seven tool definitions ≤ 1,150 tokens.

## Next
- MVP path (owner, 2026-12-24): finish Step 7, then Step 9 (Claude Code co-pilot), then a local release (Step 12, unsigned installer); Steps 8, 10, 11 and re-flow come after it. Now Step 7.8: the check (a 400-photo scratch walkthrough, the layout-repeat note, bench, docs).

## Blockers / owner actions
- Builds of `album-render` need `SKIA_BINARIES_URL` (see step-05 Notes). Build output: one `target/` on D:, with slim debug info since 2026-12-24 (it had grown to 66 GB); `cargo clean` drops stale copies.
- Owner: lab test print of the package in the PixAlbum folder (`Lab test print`). Before release: IJG and FreeType credits in the About box; trademark check for "PixAlbum".
