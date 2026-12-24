# Status
Current step: **Step 6: Print-quality export** (`docs/steps/step-06-export.md`), increments 0–5 of 8 done. Updated 2026-12-24.

## Done
- Steps 0–5: research, plan, brand, shell; library, import, previews, marking, MCP; album documents and presets; spread editor with parity renderers (results in the step files).
- Step 6.0–6.3: `crates/album-export`: Little CMS built-in profiles (sRGB, Adobe RGB-compatible, P3), Lab/ΔE00; photo layers (8/16-bit originals, whole device pixels, one Lanczos3 resample, upright, to working space); banded half-float compositing through `album-render`'s `Placed` hook (editor goldens unchanged).
- Step 6.4–6.5: output-profile conversion, page split, JPEG/TIFF/PNG with ICC and DPI, naming, zip, export goldens, colour target (worst ΔE00 0.54 8-bit JPEG, 0.05 16-bit); preflight (missing, low PPI, empty frames, text past safe area or in gutter, repeats, preset spread limits).

## Next
- Step 6.6: export run (`run.rs`: parallel spreads in a memory budget, cancel, manifest + resume), report, `JobKind::Export`, Tauri commands + bindings, `export_bench` under 2 min for 40 spreads.

## Blockers / owner actions
- Builds of `album-render` here need `SKIA_BINARIES_URL` (revocation servers unreachable; see the step-05 Notes).
- Before release: show the IJG and FreeType credit lines in the About box / licence notice.
- Owner, later: lab test print of the Step 6 test package. Optional: real-shoot benchmark; trademark check for "PixAlbum".
