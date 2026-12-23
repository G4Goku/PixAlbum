# Status
Current step: **Step 6: Print-quality export** (not started; `docs/steps/step-06-export.md` to be written from the plan). Updated 2026-12-24.

## Done
- Steps 0–4: research, plan, brand, shell; library, import, previews, marking, MCP (`status`, `photos`, `mark`); album documents, presets, Design page with the spread grid.
- Step 5 (spread editor): element model and edits; parity renderers (`crates/album-render` on skia-safe, `packages/renderer` on CanvasKit, shared goldens); editor canvas, strip, rulers and guides; select, move, resize, rotate, snap, align, reflow; photos panel, crop, swap; text with 15 bundled fonts incl. Indian scripts; backgrounds; layers, group, lock, hide, copy and paste of elements and style; palette commands. Canvas bench: 30 photos dragged at 137–144 fps (p95 ≤ 9 ms) in the release build. Results in the step file.

## Next
- Step 6: write the step file from the plan, then plan mode (export renderer on skia-safe at full resolution, LittleCMS colour, resampling, JPEG/TIFF/PNG, preflight, golden and ΔE tests).

## Blockers / owner actions
- Builds of `album-render` here need `SKIA_BINARIES_URL` (revocation servers unreachable; see the step-05 Notes).
- Optional: real-shoot benchmark (step-03 Results); trademark check for "PixAlbum"; print labs; business model.
