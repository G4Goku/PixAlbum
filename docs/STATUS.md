# Status
Current step: **Step 5: Spread editor**, increments 0–4 of 8 done (`docs/steps/step-05-editor.md`). Updated 2026-12-23.

## Done
- Steps 0–4: research, plan, brand, shell; library, import, previews, marking, MCP (`status`, `photos`, `mark`); album documents, presets, Design page with the spread grid.
- Step 5 so far: element model and edits; parity renderers (`crates/album-render` on skia-safe, `packages/renderer` on CanvasKit, shared goldens, SSIM ≥ 0.995); the editor canvas (zoom, pan, rulers, guides, image cache, spread strip); elements (select, move, resize, rotate, draw frames and shapes, snapping with smart guides, align, distribute, order, nudge, gap and margin sliders).

## Next
- Step 5.5: photos panel (Used badges), drag into frames, crop mode, swap, fit and fill.
- Then 5.6 text (the text tool) and backgrounds (fonts), 5.7 layers and styles, 5.8 bench and walkthrough.

## Blockers / owner actions
- Builds of `album-render` here need `SKIA_BINARIES_URL` (revocation servers unreachable; see the step file's Notes).
- Optional: real-shoot benchmark (step-03 Results); trademark check for "PixAlbum"; print labs; business model.
