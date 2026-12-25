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
  - both renderers get the LUT as a half-float image of N tiles (blue slices, about square) and interpolate it trilinearly in the shader from eight texel-centre reads, so they agree exactly. Half floats, because the editor's WebGL surface cannot sample 32-bit float images.
- **MCP stays at seven tools.** `edit` gains an `adjust` op (syntax in `pixalbum://help/ops`).

## Increments (each ends green)
1. **Photo adjustments:** the `adjust` model (album-doc, schema as needed), `adjust.sksl`, both renderers, parity fixture and goldens, the editor's Adjust section (live preview, one undo step a gesture, copy and paste style), MCP `adjust`.
2. **Looks**, in two parts (owner, 2026-12-25):
   - 2a: .cube parsing and the LUT image, six built-in looks of our own, the look picker with an amount, MCP `look=`; warmth about 1.5× stronger;
   - 2b: project looks (import into the bundle, list, remove), with preflight for a missing look.
3. **Colour-consistency check:** a preflight warning for a spread whose photos differ strongly in warmth or brightness, with the frame to fix.
4. **Masks and blend modes**, in two parts (owner, 2026-12-25):
   - 4a: shape masks (rectangle, oval, circle, arch), a gradient fade on photo frames, and blend modes on every element from a short list (Normal, Multiply, Screen, Overlay, Soft light, Darken, Lighten); both renderers, parity, export, editor, MCP `frames`;
   - 4b: original brush-edge masks, drawn by a shader shared by both renderers; one style, dry brush (owner).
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
- [x] 2a Built-in looks (2026-12-25):
  - Six looks of our own, made by `cargo run -p album-doc --example make_looks` into `assets/looks/` (17³ .cube files and `looks.json`): Warm film, Soft matte, Golden hour, Cool fade, Rich contrast, Sepia.
  - `album-doc` `look.rs`: `parse_cube` (sizes 2–64, TITLE, comments, DOMAIN 0–1 only; 1D LUTs and wrong counts refused with the reason), the built-ins parsed once. `Adjust` gains `look` (left out when unset) and `lookAmount` (0–100, default 100); a look at 0 % is neutral.
  - Shader: exposure, warmth, encode, **look** (mixed by its amount), contrast, saturation, decode, so black and white stays grey after a look. Warmth gain `exp2(0.5 w)`: ±100 is about 1.41 (was 1.27). `album-render`: `Grade` (adjustments + LUT), `Images::look` (built-ins by default, so export and contact sheets need no plumbing); a look that is not known draws without it.
  - Editor: Look chips (None + six) and an amount slider in the Adjust section, live preview, one undo step; looks load on first use like fonts (`lib/editor/looks.ts`), for the canvas and the strip. MCP: `adjust ... look=<id>|none amount=0-100`; an unknown id is refused with the list; ops help still under 400 tokens.
  - Tests: every built-in look at 100 %, 50 % and mixed with other adjustments against a Rust trilinear reference (within 2/255); an identity LUT changes nothing; black and white with a look has no colour; parity golden `spread-16-photo-looks` (CanvasKit SSIM 1.00000; `spread-15` regenerated for the warmth, 1.00000); export golden `export-16-looks.png`, Adobe RGB converted to sRGB SSIM 0.998; `parseCube` in TS with the Rust cases; op parsing; 1 more UI test.
  - Live on a scratch sample: looks draw in the WebGL editor and the strip; the amount slider previews, one Ctrl+Z undoes it; black and white over Golden hour stays grey; Paste style carries the look; MCP `adjust s5 look=golden-hour amount=70` changed spread 5 live, a batch with `look=teal` was refused whole with the list; the contact sheet and the exported JPEGs (spreads 4–5) show the same as the editor. App data restored.
  - Fixed on the way (broken since 10.1, found now): the export run tests counted 14 spreads; the working-space colour test now clips the wide-gamut render to sRGB before comparing, because adjusted photos reach colours past sRGB that Adobe RGB keeps.
- [x] 2b Project looks (import .cube)
  - A look imported into a project is copied unchanged into `<bundle>/looks/<id>.cube` (a `TITLE` added from the file name when it has none), so the project travels with its looks. The id is a slug of the file name (`Kodak Portra 400.cube` → `kodak-portra-400`), `-2`, `-3`, … when taken by a built-in or another project look; files over 16 MB or that `parse_cube` refuses are turned down with the reason. Only the chosen file is read.
  - `album-doc` `looks.rs`: `Looks` (built-ins first, then the bundle's, each parsed on first use), `slug_id`, `cube_title`. `album-library` `looks.rs`: `import_look`, `project_looks`, `look_uses`, `remove_look` (refused while a photo in any album uses it, saying how many and where).
  - `album-render` `WithLooks` answers `Images::look` from a project's looks: export (`Export.looks`), the app's contact sheets. The export manifest key holds a hash of each project look used, so a re-imported look renders again on resume. Preflight warns `MissingLook` for a photo whose look the project no longer has (it prints without it).
  - Editor: a `pxa://…/look/<id>` route (valid ids only) serves the bundle's file; "This project" chips under the built-ins, **Import a look…** (native file dialog, `.cube`); palette "Import a look" and "Remove the look <name>" for each project look; Help line. MCP: `adjust ... look=<id>` takes a project look, an unknown id is refused with all of them; `status` lists project looks when there are any.
  - Tests: slug ids, titles, folder loading (bad files listed but not drawn, a built-in wins); import, refusal, a second import gets `-2`, remove refused while used; a project LUT (inverting, identity) drawn by `WithLooks`; a re-imported look changes the resume key; preflight for a missing look; protocol ids; MCP op with a project look and status; UI: palette commands, `lookUrl`, issue text.
  - Live on a scratch sample with an inverting test look put into the bundle: listed under "This project", drawn in the WebGL editor and the strip; MCP `adjust p11 look=test-invert amount=60` showed live, a batch naming `look=night` was refused whole with the list; `status` names the project look; the contact sheet and the exported JPEG of spread 4 match the editor; removing it was refused while 2 photos used it ("Test invert is on 2 photos in Sample wedding…"); with the file deleted by hand, preflight and the Export page warn for both photos; with the looks taken off, the palette removed it. App data restored.
  - Fixed during the check: the `look/` route lacked `Access-Control-Allow-Origin` (the editor's fetch was blocked; photos had it); the panel's "Remove from project" showed only while the selected photo used the look, so it was always refused: removal moved to the palette, one command per project look.
- [x] 3 Colour-consistency check
  - A warning (never an error) for a photo clearly warmer, cooler, brighter or darker than the others on its spread, measured **as it prints**: `album-render` `render_frame_alone` draws each photo frame on its own (crop, adjustments, look; upright, no border, shadow or opacity) from the cached thumbnails at 96 px on the long side, and `album-export` `tone.rs` takes its mean CIE Lab (D50) over opaque pixels. No catalog change, no re-analysis.
  - Rule: per spread, the frame furthest from the median of the others is named when L* is more than 22 apart (brighter/darker) or b* more than 12 apart (warmer/cooler; black-and-white frames, set so or with chroma under 2, are left out of warmth); of two frames, the smaller is named; one issue per frame, brightness first. Warmth step 12, not 14: Sepia alone on a plain photo moves b* +13.6, Golden hour +8.5 (a mild grade passes).
  - `Problem::Tone { shift, by }`; the app adds it to preflight's issues (Export page, MCP `deliver preflight`), sorted by spread; issue texts say which way and what to do ("Cool it in Adjust, or move it"); a click opens the frame.
  - Tests: Lab of white, grey and red against reference values; warm, cool and dark outliers named; black and white left out of warmth; the smaller of two; the warmth slider takes a cast back; exposure and looks count; hidden and empty frames left out; only the spreads asked for; the frame alone (no border, shadow, rotation; rounded corners and fit bands transparent; warmth shows); message, brief and JSON; UI texts.
  - Live on a scratch sample: the 9 designed spreads give no tone warnings (calibration); 40 frames measured in 19–23 ms. Sepia on a photo of the teal spread, warmth +100 on one of the purple spread and exposure −2 on one of spread 5 were each named (warmer, warmer, darker); warmth +100 on an already golden photo stayed in family and was not; the Export page shows the texts and a click opened spread 6 with the photo selected. App data restored.
- [x] 4a Shape masks, fade and blend modes
  - Model (album-doc `mask.rs`; optional fields, no schema bump): `PhotoFrame.mask: Option<FrameMask { shape, fade }>` (left out when None; a mask that cuts nothing is dropped), `Fade { edge: left|right|top|bottom|edges, size 0.05–1 }`, and `blend` on frames, shapes and text (Normal left out of the file).
  - Rendering (album-render `mask.rs`, packages/renderer `mask.ts`, spec in step 05): the outline path clips, fills, borders and shadows the frame; the fade is a `DstIn` gradient with the same five stops in both; a fading frame casts no shadow; blends go on the element's layer, over an sRGB copy of the backdrop when the canvas is not sRGB (without it Adobe RGB export differed by up to 3.8 ΔE00 on blended elements; with it 0.30–0.36). Frames without a mask take the old path: every earlier golden is byte-identical.
  - Parity spread 17 "masks-blends" (`tests/support/scenes_mask.rs`): oval with border and shadow, circle, arch with border, soft-light photo, top fade with rounded corners, left fade with a shadow (not drawn), oval with edges fade, multiply and screen elements, an overlay ellipse at 80 %; CanvasKit vs skia-safe SSIM 0.99906. Export golden `export-17-masks-blends.png`; sRGB vs Adobe RGB (converted) SSIM 0.99866. The compose band test threshold went 0.9995 → 0.999: curved clips cross the 7-row band seams (oval 0.99961, circle 0.99986).
  - Editor: a Shape section after Adjust (Rectangle, Oval, Circle, Arch; Fade None, Left, Right, Top, Bottom, Edges; Fade size 5–100 %; "No shadow while the photo fades"), Blend chips in Style for any element; one undo step each; copy and paste style carries blend (any element) and mask (photo frames). `lib/editor/mask.ts`, tested.
  - Live on a scratch sample: MCP `frames p14 shape arch fade bottom 40`, an oval with a gold border and shadow, a multiply circle and an edges fade drew in the contact sheet, the WebGL editor and the strip; `shape star` was refused with the list. In the editor: Arch and Fade bottom on a photo (toast, "No shadow while the photo fades"), Screen, copy and paste style onto its neighbour (arch, fade and blend carried), three undos back. Spreads 4–5 exported at 300 dpi match the editor. App data restored.
  - Fixed during the check: a faint line round a fading frame whose edge fell between pixels (the `DstIn` rect's anti-aliased edge kept half of the edge pixels): the fade now covers the whole layer (`draw_paint`), with a test (edge alpha 128 before, under 8 after); the goldens were unchanged, their frames sit on whole pixels. "Rectangle" was cut off in a 4-column row (now 2 columns); Corners is hidden for oval, circle and arch frames.
  - MCP: `frames` takes `pN` as well as `s3`/`s*`, and `shape`, `fade <edge> <5-100>|none`, `blend <mode>`; `plain` resets them too. OPS_HELP shortened elsewhere to stay within 400 tokens.
- [x] 4b Brush-edge masks (shader)
  - Model: `FrameMask.brush: Option<Brush { size 0.05–1 }>` (a share of half the shorter side; left out when None). The pattern's seed is the element id. A frame with a fade or a brush edge draws no border and casts no shadow (`is_soft`).
  - Shader `assets/shaders/brush.sksl` (with `noise.sksl`), an alpha mask drawn with `DstIn` over the frame's layer by `album-render` `brush.rs` and `packages/renderer` `brush.ts`: distance inside the outline of each mask shape, ragged bites along the edge and bristle streaks parallel to it (straight edges by side, opposite sides offset so they never mirror; ovals, circles and the arch's top by angle, seamed at opposite sides and blended); one field away from corners and seams. The pass is clipped to the frame plus 1 mm and skips an interior rect where the shader returns 1; the layer is bounded to the same box.
  - Cost at 300 dpi: about 0.25 µs a band pixel (CPU raster); the 166 × 66 mm parity spread with six brushed frames takes about 150 ms more (450 vs 300 ms). A 12 × 36 in spread with three large brushed frames adds a few seconds on one core, while other spreads export in parallel.
  - Parity spread 18 "brush-edges" (`tests/support/scenes_brush.rs`): rects at sizes 0.25 and 0.7, an oval, an arch with a border and shadow (not drawn), a circle, a brush with a bottom fade, a plain frame; CanvasKit vs skia-safe SSIM 0.99996; earlier goldens byte-identical. Export golden `export-18-brush-edges.png`; sRGB vs Adobe RGB (converted) SSIM 0.99774. Unit tests: opaque inside, eaten at the edge, ragged mid-band, shapes follow their outline, the skipped interior is opaque for every shape and size, seeds.
  - Editor: an Edge row (None, Brush) and a Brush size slider in the Shape section; the note "No border or shadow while the photo fades or has a brush edge". MCP: `frames p12 brush 30` or `brush none`; `plain` clears it. OPS_HELP 398 tokens.
- [ ] 5 Ornament and overlay packs
- [ ] 6 Cover and spine
- [ ] 7 Soft-proof
- [ ] 8 PDF/X-4

## Notes
- Warmth was gentle in 10.1 (±100 a gain of about 1.27); 10.2a made it about 1.41 (owner). Strengthen again only on photographers' word: it changes the goldens.
- 10.2b: `Images::look` is the hook for project looks (export `SpreadLayers`, the app's contact sheets); the editor needs a `pxa://` route for the bundle's `looks/`.
- Photo backgrounds are not adjusted yet.
