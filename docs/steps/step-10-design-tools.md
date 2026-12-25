# Step 10 — Pro design tools

Goal: the finishing tools a studio expects, the same in the editor and in the print files. Split in two (owner, 2026-12-25), as Step 8 was:
- **10A, now:** local, no AI models and no new runtime. Photo adjustments and looks (.cube LUTs), a colour-consistency check, masks and blend modes, original ornament and overlay packs, cover and spine, soft-proof, PDF/X-4.
- **10B, later:** layered PSD/PSB export, "Edit in Photoshop" with auto-refresh, PDF/X-1a (CMYK), background removal (cutouts) and AI upscale for low-PPI photos (models downloaded on first use, as in 8B).

Done when (10A):
- adjustments, looks, masks and blend modes draw the same in the editor and in export (parity test and goldens);
- a cover with its spine exports at the lab's size for the page count and paper;
- soft-proof shows a spread through the lab's ICC profile;
- a PDF/X-4 file carries trim and bleed boxes and its output intent.

Size: XL (10A: L).

## Decisions (10.1 and 10.2; later increments are worked out when they start)
- **Non-destructive.** Adjustments and looks live on the photo frame in the album document (`PhotoFrame.adjust`). Originals and previews are never changed. A frame with no adjustments draws exactly as before, so existing goldens stay as they are.
- **Controls** (from the feature spec): exposure (−2 to +2 EV), contrast, warmth, saturation (−100 to +100), black and white, and a look with an amount (0–100 %).
- **One shader for both renderers.** `assets/shaders/adjust.sksl` is compiled by `album-render` (skia-safe) and `packages/renderer` (CanvasKit), like the textures. The photo is a child image shader, so it keeps the sampling each path uses today (linear in the editor, nearest or cubic for export's ready layers).
- **The maths has a fixed colour space.** The editor draws in sRGB and export composites in the output's RGB space (Adobe RGB for a lab profile). The shader goes through `toLinearSrgb` / `fromLinearSrgb`, so the result is the same in both:
  - exposure and warmth in linear light;
  - contrast, saturation, black and white and the look on sRGB-encoded values;
  - wide-gamut colours keep their range except through the look, whose input is clamped to 0–1.
- **Looks are .cube 3D LUTs**, input taken as sRGB-encoded (the common case):
  - built-in looks are our own, made by a script in the repo (no third-party looks);
  - imported looks are copied into the project bundle (`looks/`), so a project travels with its looks. The import goes through the native file dialog, which tests never drive;
  - both renderers get the LUT as a float strip image (N² × N) and interpolate it trilinearly in the shader.
- **MCP stays at seven tools.** `edit` gains an `adjust` op (syntax in `pixalbum://help/ops`).

## Increments (each ends green)
1. **Photo adjustments:** the `adjust` model (album-doc, schema as needed), `adjust.sksl`, both renderers, parity fixture and goldens, the editor's Adjust section (live preview, one undo step a gesture, copy and paste style), MCP `adjust`.
2. **Looks:** .cube parsing and the strip image, built-in looks, project looks (import, list, remove), the look picker with an amount, MCP `look=`.
3. **Colour-consistency check:** a preflight warning for a spread whose photos differ strongly in warmth or brightness, with the frame to fix.
4. **Masks and blend modes:** a gradient fade and original brush-edge masks on photo frames, blend modes on elements; both renderers, parity, export.
5. **Ornament and overlay packs:** original gold foil, mandala, floral and film-border overlays (made by our own code), placed from the editor's left panel.
6. **Cover and spine:** a cover spread (front, spine, back, wraps or flaps) whose spine width is the page count × the paper's thickness; edit and export.
7. **Soft-proof:** a spread previewed through the lab's ICC profile, with the out-of-gamut areas marked.
8. **PDF/X-4:** export through `pdf-writer` (check its licence): trim and bleed boxes, output intent; a check against the specification.

## Tasks
- [x] 0 Docs: this file and the ACTION_PLAN link
- [x] 1 Photo adjustments (2026-12-25):
  - `album-doc` `adjust.rs`: `PhotoFrame.adjust` (exposure ±2 EV; contrast, warmth, saturation ±100; black and white), left out of the file when unset, so no schema bump and old files read unchanged.
  - `assets/shaders/adjust.sksl` in both renderers (`album-render` `adjust.rs`, `packages/renderer` `adjust.ts`); the photo is a child shader with the sampling each path already used, and neutral frames draw the old way (every existing golden unchanged). skia-safe pins the shader's working space to sRGB, because `render_spread` and contact sheets draw on surfaces without a colour space, where `toLinearSrgb` does nothing; CanvasKit's surfaces are sRGB already.
  - Editor: an Adjust section under Photo (four sliders with live preview, one undo step a gesture, Black and white, Reset adjustments); Copy style / Paste style carries adjustments between photo frames; palette "Reset photo adjustments"; a Help line. MCP: `edit` op `adjust p12|s3|s* exposure= contrast= warmth= saturation= bw|color|none` (ops help still under 400 tokens).
  - Tests: the shader against a Rust copy of its maths (10 cases, within 2/255), black and white has no colour, parity golden `spread-15-photo-adjust` (CanvasKit SSIM 1.00000), export golden `export-15-adjust.png`, an Adobe RGB export converted to sRGB matches the sRGB export (SSIM 0.998); op parsing and applying; 5 UI tests.
  - Live on a scratch sample: sliders preview and save, one Ctrl+Z undoes one gesture, black and white, Paste style onto another photo, MCP `adjust` on two spreads followed live by the window, out-of-range refused with the range; the contact sheet and the exported JPEG show the same as the editor. App data restored.
- [ ] 2 Looks
- [ ] 3 Colour-consistency check
- [ ] 4 Masks and blend modes
- [ ] 5 Ornament and overlay packs
- [ ] 6 Cover and spine
- [ ] 7 Soft-proof
- [ ] 8 PDF/X-4

## Notes
- Warmth is gentle: ±100 is a red/blue gain of about 1.27 in linear light. −40 on an already orange photo barely shows. Strengthen it if photographers find it weak, before looks build on it (it changes the goldens).
- Photo backgrounds are not adjusted yet.
