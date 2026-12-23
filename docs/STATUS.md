# Status
Current step: **Step 5: Spread editor**, increments 0–3 of 8 done (`docs/steps/step-05-editor.md`). Updated 2026-12-23.

## Done
- Steps 0–4: research, plan, brand, shell; library, import, previews, marking, MCP (`status`, `photos`, `mark`); album documents, presets, Design page with the spread grid.
- Step 5 so far: element model and edits; parity renderers (`crates/album-render` on skia-safe, `packages/renderer` on CanvasKit, shared goldens, SSIM ≥ 0.995); the editor canvas (zoom, pan, rulers, guides, image cache, spread strip).

## Next
- Step 5.4: elements (select, move, resize, rotate, tools, nudge, z-order, snapping, align, reflow).
- Then 5.5 photos, 5.6 text and backgrounds (fonts), 5.7 layers and styles, 5.8 bench and walkthrough.

## Blockers / owner actions
- Builds of `album-render` here need `SKIA_BINARIES_URL` (revocation servers unreachable; see the step file's Notes).
- Optional: real-shoot benchmark (step-03 Results); trademark check for "PixAlbum"; print labs; business model.
