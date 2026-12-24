# Status
Current step: **Step 6: Print-quality export** (`docs/steps/step-06-export.md`), increments 0–6 of 8 done. Updated 2026-12-24.

## Done
- Steps 0–5: research, plan, brand, shell; library, import, previews, marking, MCP; album documents and presets; spread editor with parity renderers (results in the step files).
- Step 6.0–6.3: `crates/album-export`: Little CMS built-in profiles (sRGB, Adobe RGB-compatible, P3), Lab/ΔE00; photo layers (8/16-bit originals, whole device pixels, one Lanczos3 resample, upright, to working space); banded half-float compositing through `album-render`'s `Placed` hook (editor goldens unchanged).
- Step 6.4–6.6: output conversion, pages, JPEG/TIFF/PNG with ICC + DPI, naming, zip, export goldens, colour target (worst ΔE00 0.54 8-bit JPEG); preflight; export run (parallel within 1 GB, cancel + resume, report), Tauri export commands; bench 40 × 12 × 36 in JPEG in 72.9 s.

## Next
- Step 6.7: Export page (album, settings, folder, Check, Export with progress, Show files), palette commands, MCP `deliver`.

## Blockers / owner actions
- Builds of `album-render` here need `SKIA_BINARIES_URL` (revocation servers unreachable; see the step-05 Notes). D: has about 8 GB free: run export tests and release builds with `CARGO_TARGET_DIR` on C:.
- Before release: show the IJG and FreeType credit lines in the About box / licence notice.
- Owner, later: lab test print of the Step 6 test package. Optional: real-shoot benchmark; trademark check for "PixAlbum".
