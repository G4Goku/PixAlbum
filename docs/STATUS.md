# Status
Current step: **Step 7: Templates & Auto Build** (`docs/steps/step-07-templates.md`), increment 0 of 9 done. Updated 2026-12-24.

## Done
- Steps 0–5: research, plan, brand, shell; library, import, previews, marking, MCP; album documents and presets; spread editor with parity renderers (results in the step files).
- Step 6 (`docs/steps/step-06-export.md`): `crates/album-export` (Little CMS profiles, one Lanczos3 resample, banded half-float compositing, JPEG/TIFF/PNG with ICC + DPI, pages, zip, preflight, parallel run with cancel + resume, report); bench 40 × 12 × 36 in in 72.9 s; Export page, palette commands, MCP `deliver`; in-app walkthrough; lab test package (`examples/lab_test`).

## Next
- Step 7.1: `crates/album-layout` template model, geometry, the six style token sets and the seed library (about 150 layouts) with a review sheet.

## Blockers / owner actions
- Builds of `album-render` need `SKIA_BINARIES_URL` (see step-05 Notes). D: has about 8 GB free: run export tests and release builds with `CARGO_TARGET_DIR` on C:.
- Owner: lab test print of the package in the PixAlbum folder (`Lab test print`). Before release: IJG and FreeType credits in the About box; trademark check for "PixAlbum".
