# Step 5 — Spread editor

Goal: designing by hand feels fast and precise, and what the editor shows is what prints.
Done when: a 40-spread album can be designed by hand at 60 fps with 30 photos on a spread, and the parity test (editor vs export renderer) passes. Size: XL.

## Decisions
- **Bundled fonts** (owner): a curated set of about 14 families (~8 MB), all OFL, committed in `assets/fonts/` with `fonts.json` (family → files, scripts, sample text):
  - serifs: Playfair Display, Cormorant Garamond, Lora;
  - sans: Montserrat, Poppins;
  - scripts: Great Vibes, Allura;
  - Indic, as Noto Sans: Malayalam, Tamil, Devanagari, Telugu, Kannada, Bengali, Gujarati, Gurmukhi;
  - Regular and Bold, plus Italic where the family has one.
- **Two renderers, one specification.**
  - `packages/renderer` (TS, CanvasKit) draws in the editor.
  - `crates/album-render` (Rust, skia-safe) draws for export (Step 6).
  - They follow the same drawing order and crop maths (shared test vectors), and use the same SkSL shaders (`assets/shaders/`) and font files.
- **Versions:**
  - `canvaskit-wasm` 0.42.0 (2026-08-18);
  - `skia-safe` at the nearest milestone, 0.153.x (m153), with `textlayout`; Windows prebuilt binaries, so no LLVM is needed.
  - The parity test guards any drift between the two.
- **Parity through shared goldens.**
  - skia-safe renders reference PNGs into `fixtures/render/` (refreshed with `UPDATE_GOLDENS=1`).
  - `cargo test -p album-render` checks skia-safe against them; Vitest checks CanvasKit (Node, CPU raster) against the same files.
  - Similarity is SSIM, our own small implementation on each side (`dssim` is AGPL).
  - The goldens also start Step 6's golden-image tests.
- **Editor drawing:**
  - one WebGL canvas, redrawn only when something changed;
  - an SVG overlay for handles, guides, smart guides and rulers;
  - photos are decoded from the `pxa://` preview with `createImageBitmap`, at the size needed on screen (256, 512, 1024 or 2048 px), and kept as GPU textures in an LRU cache (~300 MB).
- **Live changes** (drag, resize, crop, sliders) preview locally. On release they become one `album_edit`: one undo step with a plain label.
- **Model:** new fields and variants are additive and optional, so the schema stays 1 (nothing has shipped).
- **Navigation:** the Step 4 spread grid stays as "All spreads". Double-click or Enter opens a spread in the editor.
- **Security:** the CSP gains only `'wasm-unsafe-eval'` in `script-src`, so CanvasKit can compile.
- **Backgrounds use no third-party art.** Textures (paper, linen, canvas, speckle) are procedural SkSL shaders, the same code on both sides.

## Renderer specification (TS and Rust match step for step)
1. The surface is the trim box plus bleed, at the chosen pixels per mm, with the origin at the trim box's top-left.
2. The background fills the bleed box.
3. Elements draw in order, bottom first, skipping hidden ones. Each one:
   - rotates about its centre;
   - gets an opacity layer and a drop shadow;
   - is clipped to its rounded rect;
   - draws its content, then its border inside the edge.
   - Since 10.4a: a blend mode other than Normal goes on the element's layer paint with its opacity. On a canvas that is not sRGB (export's working space), an sRGB layer made from what is below (`INIT_WITH_PREVIOUS`) wraps it, so blends act on sRGB values as in the editor. A photo frame's mask (`mask.rs` / `mask.ts`) sets the outline that clips it, fills it when empty and carries its border and shadow: a rect with rounded corners (drawn as before), an oval, the largest centred circle, or an arch (half circle of radius `min(w/2, h)` on top). A fade draws the frame in a layer and then a linear gradient over the whole layer (`draw_paint`, so no anti-aliased rect edge) with `DstIn`: stops `RAMP` = 0, 0.15625, 0.5, 0.84375, 1 (near a smoothstep) over the fade size × the frame's width or height from that edge, or for `edges` over size × half the shorter side on both axes, mirrored. Since 10.4b a brush edge (`brush.rs` / `brush.ts`) draws `assets/shaders/brush.sksl` with `DstIn` in the same layer, clipped to the frame plus 1 mm with an interior rect left out (uniforms: w, h, shape 0–3, radius, band width = size × half the shorter side, seed = element id). The layer is bounded to the frame plus 1 mm. A frame with a fade or a brush edge draws no border and casts no shadow. Since 10.5 a shape of kind `ornament` draws its catalogue art (`assets/ornaments/ornaments.json`, `ornament.rs` / `ornaments.ts`): the path data (absolute M, L, C, Z, space-separated) read into one path filled non-zero; art scaled by min(w / vw, h / vh) and centred; a strip as n = max(1, round(w / (vw · h / vh))) tiles, each scaled w / (n · vw) across and h / vh down. Fill, stroke, shadow silhouette, opacity and blend as other shapes. A shape with a `foil` paints its fill (a line its stroke) with `assets/shaders/foil.sksl` (with `noise.sksl`) in its own mm, working space sRGB; uniforms: dark, mid, light (4 floats each, from the catalogue), w, h, seed = id mod 997.
4. Photo crop: the fill scale is `max(fw/iw, fh/ih) × zoom`. A zoom below 1 fits the photo, with letterboxing. The cases are in `fixtures/render/crop-cases.json`, which both sides test.
5. Text uses Skia Paragraph with only the bundled fonts: the family, then the eight Indian-script Noto families as fallbacks, then Poppins. It is laid out in hundredths of a millimetre (`UNITS_PER_MM` = 100) with hinting off, and drawn scaled back. 1 pt = 25.4/72 mm. Lines wrap to the box width, the line height is a multiple of the size (half leading), and letter spacing is in points. Bold is used only where the family has a 700 face, and italic only where it has one. Text is never clipped to its box, and its shadow paints the paragraph again in the shadow colour.
6. Shapes are a rectangle (with corner radius), an ellipse or a line, each with fill and stroke.
7. Guides belong to the overlay and are never rendered.

## Increments (each ends green)
0. Docs: this file; ACTION_PLAN link; licences; system-design (renderer package, album-render crate, parity, assets).
1. **Model and element edits** (`album-doc`):
   - all elements get opacity, shadow, locked, hidden and group; text gets weight, italic, line height and letter spacing; shapes get a corner radius;
   - backgrounds: colour, gradient, photo, texture;
   - edits: add, insert, remove, update and arrange elements, with inverses and labels;
   - tests: round trips, random undo/redo sequences, `check()`, fixture and snapshot.
2. **Render core** (no text yet):
   - texture shaders, `packages/renderer`, `crates/album-render`;
   - the crop-case table and SSIM on both sides;
   - goldens for backgrounds, frames (fill, fit, crop, rotation, radius, border, shadow, opacity) and shapes.
3. **Editor canvas:**
   - CanvasKit in the app (CSP, wasm asset);
   - layout, zoom and pan, guides, rulers;
   - image cache with real previews;
   - spread strip with reorder; opening a spread from the grid.
4. **Elements:**
   - select, move, resize, rotate; the frame, text and shape tools;
   - delete, duplicate, nudge, z-order;
   - snapping and smart guides, align and distribute, gap and margin reflow.
5. **Photos:**
   - the photos panel with Used badges;
   - drag into a frame or onto empty space;
   - crop mode; swap, replace, fit and fill.
6. **Text and backgrounds:**
   - fonts, the text tool, its editing overlay and inspector;
   - text goldens (Latin plus Malayalam, Tamil, Devanagari and Bengali);
   - background panel: colour, gradient, photo, texture, colours from the photos.
7. **Layers and styles:**
   - layers panel; group, lock and hide; multi-select;
   - copy and paste elements and style;
   - border, radius, shadow and opacity in the inspector; keys and palette commands.
8. **Performance and check:**
   - canvas bench (40 spreads, 30 photos on a spread, drag at fit and 200%, p95 frame ≤ 16.7 ms);
   - fix what falls short, then the walkthrough in the app; docs.

## Tasks
- [x] 0 Docs
- [x] 1 Model and element edits: element types moved to `element.rs` with constructors and `check()`; every element has opacity, shadow, locked, hidden and group; text has weight, italic, line height, letter spacing; shapes a corner radius. Backgrounds: colour, gradient, photo, procedural texture (`Background::check`). `edit_elements.rs`: add (fresh ids; redo is an insert), insert, remove, update by id, arrange, with plain labels, 500 elements per spread. Random undo/redo sequences include element edits; the Step 4 file stays as a fixture (`album-v1-step4.json`) and still loads.
- [x] 2 Render core and parity goldens: shared SkSL textures in `assets/shaders/` (paper, linen, canvas, speckle; hash noise without `sin`, so wasm and native agree); `crates/album-render` (skia-safe 0.153.3: backgrounds, frames with crop, radius, inner border, shadow, opacity, rotation; shapes; SSIM; PNG) and `packages/renderer` (CanvasKit 0.42.0, the same steps). `fixtures/render/`: parity album (9 spreads), two generated test photos, crop cases, manifest, goldens (498 × 198 px). Measured CanvasKit vs skia-safe SSIM: 0.9986–1.0000 (textures identical); thresholds 0.995 both sides.
- [x] 3 Editor canvas: CanvasKit loads on first use (`lib/canvaskit.ts`, wasm via Vite `?url`; CSP adds `'wasm-unsafe-eval'` to `script-src` and `'self'` to `connect-src`, to fetch the wasm). `SpreadEditor`: bar (all spreads, previous/next, save state, zoom −/%/+, guides, undo/redo), rulers in the preset's unit, one WebGL canvas drawn only when something changed (one `GrDirectContext`, surface remade on resize, a lost context remounts it), SVG overlay dimming the bleed with bleed, safe, fold and gutter guides. Ctrl+wheel zooms at the pointer, wheel and Shift+wheel scroll, Space-drag or middle-drag pans; Ctrl+0 fit, Ctrl+1 actual size, Ctrl+=/- zoom, Ctrl+; guides, PageUp/PageDown/Home/End, Esc back. `ImageCache`: previews resized to 256/512/1024/2048 for the zoom, GPU textures, 300 MB least-recently-drawn budget, the old image shown until a remade preview arrives. Spread strip: CPU thumbnails by the same renderer (`lib/editor/thumbs.ts`, a few per frame, redrawn only when that spread changes), drag to reorder (also between thumbnails), add after the open spread. The grid opens a spread on double-click or Enter. Editor-only `emptyFill` shows frames with no photo. Checked in the app on a 12-photo scratch project.
- [x] 4 Elements: pure helpers in `lib/editor/` with tests: geometry (rotated boxes, lines), hit (front-most, rotation, lines by distance, marquee, groups), transform (resize from a handle keeping the opposite side, rotation-aware, Shift ratio, Alt from the centre; group scale and rotate; line ends), snap (page edges, centres, fold, safe area, bleed, other elements; 6 screen px; smart guides), align (to the page for one element, to each other for several; distribute; restack), reflow (gap and margin: shared edges move about their midpoints, the layout scales into the new margin; per page unless an element crosses the fold), create (new frames, rectangles, ellipses, lines). `store/elements.ts`: selection, tool, a live preview saved as one `updateElements` on release, nudges that add up until the key is let go. Canvas: click, Shift/Ctrl-click, marquee, drag, 8 resize handles and a rotate handle (Shift 15°), line end handles, Alt turns snapping off, Esc cancels a drag. Tool rail (V F R E L), arrange panel (align, distribute, order, duplicate, delete, gap and margin sliders in the preset's unit). Keys: Del, arrows (Shift 10 mm), Ctrl+D, Ctrl+A, [ ] and Ctrl+[ ], Esc clears the selection, then the tool, then goes back. Sliders and checkboxes keep only their own keys, so Ctrl+Z works after one is moved (`lib/keys.ts`). The text tool moves to increment 6, with text rendering. Checked in the app on a 12-photo scratch project.
- [x] 5 Photos: Photos panel beside the canvas (`PhotosPanel`, its own list in `store/photoList.ts`, kept current with imports, marks and new previews): picks first, rejects last and faded; All, Picks, Unused; "Used ×n" from `usage()` (frames and photo backgrounds). Drag (pointer-based, `store/photoDrag.ts`; the canvas registers as the drop target) onto a frame to fill or replace, onto empty space for a frame shaped like the photo (long side half the page's shorter side); the target frame lights up. A grip on a selected filled frame drags its photo to another frame: swap, or move into an empty one. Click a photo to fill the selected frame. Crop mode (`store/crop.ts`, `useCropPointer`, `CropOverlay`): double-click or Enter; drag pans in the frame's own directions (turned frames too), the wheel zooms (saved when it rests), the photo outside the frame shows faded; Enter, Esc or a press outside ends it. Photo section in the side panel: Fit, Fill, Crop, Take out, Zoom slider. Crop maths in `lib/editor/crop.ts` (pan, zoom not below fit, clamp to the photo's edges), drop helpers in `lib/editor/photos.ts`, both tested. `album_edit` fills empty fingerprints from the catalog (`Edit::photo_refs_mut`, `album_catalog::fingerprints`); an unknown photo id is refused. Checked in the app on a 12-photo scratch project.
- [x] 6 Text and backgrounds: 15 OFL families in `assets/fonts/` with `fonts.json` (group, sample word, script ranges); `album-doc` `fonts()` resolves styles and fallback stacks and refuses a font that isn't bundled. Text in both renderers (`album-render` `text.rs`, `packages/renderer` `text.ts` + `fonts.ts`: a `FontSet` that loads only the files a spread needs, plus a paragraph cache). Goldens for Latin, Malayalam, Tamil, Devanagari and Bengali, and `fixtures/render/text-cases.json` (heights, widths and line counts that both sides must match to 0.01 mm). Editor: Text tool (T), click or drag, then type in a textarea laid over the box (rotated with it, in the same fonts through CSS); double-click or Enter edits; the box grows to fit; clearing the words deletes it. Text section: grouped font picker with samples in each face, bold and italic (off where the family has no such face), alignment, size, colour, line and letter spacing. Background section (shown when nothing is selected): colour, gradient (from, to, direction), photo (drag one into the well; strength and fade colour), texture (paper, linen, canvas, speckle; colour, ink, scale), and six colours from the spread's photos (median cut, `swatches.ts`). Sliders and the colour field preview live and save one undo step on release. The strip thumbnails wait for fonts. Checked in the app: Latin and Malayalam in one box, each font group, every background kind, undo and redo.
- [x] 7 Layers and styles: the left panel has Photos and Layers tabs (`LeftPanel`). Layers (`LayersPanel`, `lib/editor/layers.ts`, tested): front first, thumbnails for filled frames, groups shown once where their front member is and opened by a chevron, click or Shift/Ctrl-click to select, drag to reorder (a member stays in its group, others move past whole groups, a gold line shows where), lock and eye buttons on each row and group. `store/layers.ts`: group (members made contiguous), ungroup (a group left with one member ends), lock, hide, move. Copy, cut and paste of elements (`store/clipboard.ts`): groups stay groups with new ids, copies are unlocked; the first paste onto another spread keeps its place, later pastes and pastes on the source spread step 5 mm (`pasteSteps`); elements that would miss a smaller spread move to its middle (`onto`). Copy and paste of style (`lib/editor/style.ts`, tested): opacity, shadow, corners, border or outline, fill and text style, each where it applies. Inspector: Style (opacity, corners for frames and rectangles, border/outline/line width and colour, filled and fill colour for shapes) and Shadow (on/off, colour, across, down, softness, strength); locked selections show the values greyed out. Order section: front, forward, backward, back, duplicate, delete, group, ungroup, lock, hide. Keys: Ctrl+C/X/V, Ctrl+Alt+C/V, Ctrl+G, Ctrl+Shift+G/L/H (letters also matched by `key`, for layouts and tools without a scan code). Album palette commands for the tools, selection, clipboard, grouping, lock, hide, order and the left-panel tabs (`lib/paletteSpread.ts`, tested); the palette now sits above the editor's tool rail. Checked in the app: styles copied between a rectangle and a frame, group, lock and hide from rows and keys, drag reorder, copy to another spread and back, palette commands, undo and redo.
- [x] 8 Performance and check: palette "Measure canvas dragging" (`store/canvasBench.ts`): on the open spread it tops the elements up to 30 filled photo frames in a 6 × 5 grid (`lib/editor/benchScene.ts`, preview only, nothing saved), selects them and drags them for 3 s at fit and 3 s at 200 % through the same move step as the pointer (`lib/editor/drag.ts`, now shared with `useCanvasPointer`), after waiting for the photos to load (`imagesLoading()`); clicks, keys and the wheel are held back meanwhile and Esc stops it. The result goes to the toast and a `perf` line per zoom to the app log. No performance fixes were needed (Results). Walkthrough on a 40-spread album in dev and release builds; it found that widening a text box left it as tall as before, covering what was under it: a resize that changes a text box's width now fits its height to the text (`fitResized`).

## Notes
- **This machine cannot reach Windows' certificate-revocation servers** (`CRYPT_E_REVOCATION_OFFLINE`), so Cargo downloads need `CARGO_HTTP_CHECK_REVOKE=false` and skia-bindings' `curl` download fails. The Skia archive was fetched with `curl --ssl-no-revoke` and `SKIA_BINARIES_URL=file://…/skia-binaries-{key}.tar.gz` pointed at it. Without prebuilt binaries skia-bindings falls back to a source build, which needs LLVM. CI and normal networks download the binaries by themselves.

- **Text parity:** skia-safe on Windows has no FreeType and shapes with DirectWrite, while CanvasKit uses FreeType, which keeps sizes in 1/64 units. Laying text out in tenths of a millimetre left widths about 0.02 mm apart; hundredths brought every case under 0.01 mm. Measured SSIM: Latin 0.9870, Malayalam 0.9940, Bengali 0.9953, Tamil 0.9956, Devanagari 0.9969 (the glyph edges are anti-aliased differently); the threshold is 0.98 for text spreads and stays 0.995 for the rest (0.9986–1.0000).

- In `pnpm dev`, a change to `packages/renderer` hot-reloads `store/editor.ts` and leaves two editor stores (keys stop opening spreads); reload the window (F5). Production builds are unaffected.

## Results
Machine: Intel Core 5 210H laptop (Intel graphics and an RTX 3050 Laptop GPU; WebView2 picks), 16 GB, Windows 11, 1920 × 1080 at 144 Hz, 125 % scaling.

Canvas bench: a 40-spread album, 30 photos (2048 px previews of 3000 × 2000 test JPEGs) on spread 1, all dragged for 3 s per zoom; frame times between animation frames, "late" = over 25 ms.

| Build, canvas | Zoom | fps | p50 | p95 | Slowest | Late |
|---|---|---|---|---|---|---|
| Release, 852 × 590 px (maximised) | fit (34 %) | 144 | 7 ms | 7 ms | 13 ms | 0 of 432 |
| Release, 852 × 590 px | 200 % | 137 | 7 ms | 9 ms | 14 ms | 0 of 413 |
| Dev, 596 × 596 px | fit (23 %) | 139 | 7 ms | 7 ms | 63 ms (first frame of 30 new textures) | 2 of 418 |
| Dev, 596 × 596 px | 200 % | 137 | 7 ms | 8 ms | 14 ms | 0 of 413 |

Done when: met. Dragging 30 photos stays at the display's 144 Hz at fit and above 130 fps at 200 % (target p95 ≤ 16.7 ms); the parity tests pass (`cargo test -p album-render`, `@pixalbum/renderer` Vitest; SSIM ≥ 0.995, text ≥ 0.98).

Walkthrough (40-spread "Hindu wedding, Kerala" album, 12 × 12 square, 40 test photos): photos dragged in, a Latin and Malayalam text box, a rectangle with rounded corners and a shadow, its style pasted onto a photo, crop mode, marquee, group and lock, paper texture, gap reflow (the locked group stayed put); undo of every step back to an empty spread and redo to the same spread; the project reopened in the release build with everything in place (history too); then the bench. Originals unchanged; the test data was removed afterwards.

Follow-ups (small, not blocking):
- The "All spreads" grid draws empty pages; it could reuse the strip's thumbnails.
- With a mixed selection, the Drop shadow box shows one element's state, not "mixed".
- A rectangle with no fill and no outline is invisible except when selected.
- A one-off blank canvas after picking Great Vibes (increment 6) was never reproduced.
