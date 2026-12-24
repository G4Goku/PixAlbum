# Status
Current step: **Step 7: Templates & Auto Build** (`docs/ACTION_PLAN.md`); its step file is still to write. Updated 2026-12-24.

## Done
- Steps 0–5: research, plan, brand, shell; library, import, previews, marking, MCP; album documents and presets; spread editor with parity renderers (results in the step files).
- Step 6 (`docs/steps/step-06-export.md`): `crates/album-export` (Little CMS profiles, one Lanczos3 resample, banded half-float compositing, JPEG/TIFF/PNG with ICC + DPI, pages, zip, preflight, parallel run with cancel + resume, report); bench 40 × 12 × 36 in in 72.9 s; Export page, palette commands, MCP `deliver`; in-app walkthrough; lab test package (`examples/lab_test`).

## Next
- Step 7: write `docs/steps/step-07-templates.md` from the plan, then start.

## Blockers / owner actions
- Builds of `album-render` need `SKIA_BINARIES_URL` (see step-05 Notes). D: has about 8 GB free: run export tests and release builds with `CARGO_TARGET_DIR` on C:.
- Owner: lab test print of the package in the PixAlbum folder (`Lab test print`). Before release: IJG and FreeType credits in the About box; trademark check for "PixAlbum".
