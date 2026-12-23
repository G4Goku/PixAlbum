# Status
Current step: **Step 5: Spread editor**, increments 0–7 of 8 done (`docs/steps/step-05-editor.md`). Updated 2026-12-24.

## Done
- Steps 0–4: research, plan, brand, shell; library, import, previews, marking, MCP (`status`, `photos`, `mark`); album documents, presets, Design page with the spread grid.
- Step 5 so far: element model and edits; parity renderers (`crates/album-render` on skia-safe, `packages/renderer` on CanvasKit, shared goldens, SSIM ≥ 0.995, text ≥ 0.98); the editor canvas (zoom, pan, rulers, guides, image cache, spread strip); elements (select, move, resize, rotate, draw frames and shapes, snapping with smart guides, align, distribute, order, nudge, gap and margin sliders); photos (Photos panel with Used badges, drag into frames or onto empty space, swap, crop mode, fit and fill); text and backgrounds (15 bundled fonts with Indian scripts, text tool and in-place typing, text inspector, text goldens; colour, gradient, photo and texture backgrounds, colours from the spread's photos); layers and styles (Layers panel with drag reorder, group, lock, hide; copy and paste of elements and style; opacity, corners, border, fill and shadow in the inspector; palette commands).

## Next
- Step 5.8: canvas bench (40 spreads, 30 photos on one, p95 ≤ 16.7 ms at fit and 200%), fixes, in-app walkthrough, step results.

## Blockers / owner actions
- Builds of `album-render` here need `SKIA_BINARIES_URL` (revocation servers unreachable; see the step file's Notes).
- Optional: real-shoot benchmark (step-03 Results); trademark check for "PixAlbum"; print labs; business model.
