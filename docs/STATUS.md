# Status
Current step: **Step 7: Templates & Auto Build** (`docs/steps/step-07-templates.md`), increments 0–3 of 8 done. Updated 2026-12-24.

## Done
- Steps 0–5: research, plan, brand, shell; library, import, previews, marking, MCP; album documents and presets; spread editor with parity renderers (results in the step files).
- Step 6 (`docs/steps/step-06-export.md`): `crates/album-export` (Little CMS profiles, one Lanczos3 resample, banded half-float compositing, JPEG/TIFF/PNG with ICC + DPI, pages, zip, preflight, parallel run with cancel + resume, report); bench 40 × 12 × 36 in in 72.9 s; Export page, palette commands, MCP `deliver`; in-app walkthrough; lab test package (`examples/lab_test`).
- Step 7.0–7.2: step file; `crates/album-layout` (template notation, geometry, style tokens for six styles, 153 seed layouts, review sheet), smart crop and layout scoring with reasons. Build output slimmed: a full build is 4.8 GB (was 66 GB).
- Step 7.3: Layouts tab in the editor: ranked layouts for the spread's photos, one click to apply (one undo step), Shuffle, save a spread as a layout (`layouts.json` in app data); walkthrough done.

## Next
- Step 7.4: Auto Build core (`build.rs`: chapters, pacing, hero spreads, best layout per spread) and `examples/build_bench` (400 photos to 30 spreads, timed). Face detection is in Step 8 (compact, local app first).

## Blockers / owner actions
- Builds of `album-render` need `SKIA_BINARIES_URL` (see step-05 Notes). Build output: one `target/` on D:, with slim debug info since 2026-12-24 (it had grown to 66 GB); `cargo clean` drops stale copies.
- Owner: lab test print of the package in the PixAlbum folder (`Lab test print`). Before release: IJG and FreeType credits in the About box; trademark check for "PixAlbum".
