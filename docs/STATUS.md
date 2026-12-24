# Status
Current step: **Step 6: Print-quality export** (`docs/steps/step-06-export.md`), increments 0–7 of 8 done. Updated 2026-12-24.

## Done
- Steps 0–5: research, plan, brand, shell; library, import, previews, marking, MCP; album documents and presets; spread editor with parity renderers (results in the step files).
- Step 6.0–6.6: `crates/album-export`: Little CMS profiles, Lab/ΔE00; photo layers (one Lanczos3 resample); banded half-float compositing; JPEG/TIFF/PNG with ICC + DPI, pages, naming, zip, goldens, colour target (worst ΔE00 0.54); preflight; export run (parallel in 1 GB, cancel + resume, report); bench 40 × 12 × 36 in JPEG in 72.9 s.
- Step 6.7: Export page (settings, print sheet, check list into the editor, progress, Show files), palette commands, MCP `deliver` (preflight table or export job).

## Next
- Step 6.8: in-app walkthrough on a scratch project (export, cancel, resume, `deliver`), fonts in an installed build, the lab test package, docs.

## Blockers / owner actions
- Builds of `album-render` need `SKIA_BINARIES_URL` (see step-05 Notes). D: has about 8 GB free: run export tests and release builds with `CARGO_TARGET_DIR` on C:.
- Before release: show the IJG and FreeType credit lines in the About box. Owner, later: lab test print of the test package; trademark check for "PixAlbum".
