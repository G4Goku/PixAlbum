# Status
Current step: **Step 6: Print-quality export** (`docs/steps/step-06-export.md`), increments 0–1 of 8 done. Updated 2026-12-24.

## Done
- Steps 0–5: research, plan, brand, shell; library, import, previews, marking, MCP; album documents and presets; spread editor with parity renderers (results in the step files).
- Step 6.0–6.1: step file; `crates/album-export` with Little CMS (lcms2 6.3, bundled 2.20) built-in ICC v2 profiles (sRGB, Adobe RGB-compatible, Display P3), conversions, Lab and ΔE00 (Sharma vectors pass).

## Next
- Step 6.2: photo layers (`source.rs`, `layer.rs`): decode originals 8/16-bit with orientation, visible area and source rectangle, one Lanczos3 resample, colour to the working space.

## Blockers / owner actions
- Builds of `album-render` here need `SKIA_BINARIES_URL` (revocation servers unreachable; see the step-05 Notes).
- Owner, later: lab test print of the Step 6 test package. Optional: real-shoot benchmark; trademark check for "PixAlbum".
