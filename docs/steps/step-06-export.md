# Step 6 — Print-quality export

Goal: files any lab accepts, at the best quality the originals allow.
Done when: 40 spreads at 12 × 36 in and 300 DPI export in under 2 minutes, the golden-image tests pass, the colour test passes with ΔE00 < 1, and a real test print from a lab looks right. Size: L.

## Decisions
- **Default folder** (owner): `Pictures\PixAlbum Exports\<project>\<album>`. It can be changed per export and is never inside a photo folder. A folder that already holds files PixAlbum did not write gets a new one named "(2)".
- **Lab print** (owner): later, as an owner action. Increment 8 makes a small test package (colour patches, text, photos, fine lines) to print at their usual lab.
- **New crate `crates/album-export`** holds the whole pipeline, testable without the app. Photo paths come through a `Sources` trait that the app fills from the catalog. `album-render` stays the single drawing code; it only gains a hook for full-resolution photo layers.
- **Colour: LittleCMS through `lcms2` 6.x** (MIT; builds its bundled C source). It has every rendering intent, black-point compensation, LUT lab profiles, half-float pixels, and it creates and saves profiles; it also prepares CMYK and soft-proofing. `moxcms` stays for previews.
- **Built-in output profiles, generated with lcms2** (no third-party ICC files): sRGB, "Adobe RGB (1998) compatible" (published primaries and gamma), Display P3. A lab's own `.icc`/`.icm` can be chosen. Intents: relative colorimetric with black-point compensation (default), or perceptual.
- **Working space = the output's RGB space** for the built-ins; Adobe RGB-compatible when exporting through a lab profile. The Skia surface is tagged with it; document colours and textures are sRGB (as in the editor) and Skia converts them. With sRGB (the default) nothing converts, so the export matches the editor.
- **Encoders:** `jpeg-encoder` (MIT/Apache-2.0, pure Rust): 4:4:4, quality up to 100, ICC in APP2, DPI in JFIF. `tiff` (MIT) and `png` (MIT/Apache) as direct dependencies. `zip` (MIT), stored entries only.

## The original-quality contract (per spread)
1. Originals are read-only; exports go only to the chosen folder.
2. Each photo layer:
   - decode the original (8/16-bit) and apply EXIF orientation from the catalog;
   - work out the visible area in device pixels (frame ∩ placed photo, snapped to whole pixels) and the matching source rectangle (fractional);
   - resample once from that rectangle to that size (Lanczos3, `fast_image_resize` crop);
   - convert embedded ICC (sRGB if none) → working space (lcms2), then drop the original;
   - rotated frames: pre-scale to at most 2× the target, then draw with a cubic resampler (Mitchell);
   - precision follows the output: 8-bit buffers for 8-bit files, 16-bit for 16-bit files.
3. Composite in bands on an RGBA half-float surface tagged with the working space, through `album_render::draw_spread`. Layers draw 1:1 at whole pixels inside the frame's clip, so there is no second resample. A band keeps the surface ≤ 64 MB.
4. Convert each band once, working → output (lcms2); skipped when they are the same.
5. Encode once: JPEG, TIFF 8/16-bit (LZW or Deflate) or PNG 8/16-bit, always with ICC and DPI. Spreads or pages (split at the fold, no bleed at the fold); names from the preset's pattern (`{album}`, `{spread:02}`, `{page}`); optional zip.
6. Report: settings, profile, effective PPI per photo, warnings, a blake3 checksum per file.

## Crate `album-export` (modules < 400 lines, each tested)
- `settings.rs`: format (JPEG quality, TIFF bits and compression, PNG bits), profile, intent, DPI, spreads or pages, naming, zip, range. Defaults from the album's preset; saved per album in the bundle (`exports/<album id>.json`), outside undo.
- `profiles.rs`: built-in profiles, ICC files, cached transforms; Lab and ΔE00 (Sharma test vectors).
- `source.rs`: decodes an original (8/16-bit, orientation, ICC).
- `layer.rs`: placement maths (visible area, source rectangle, snapping) on `album_render::photo_placement`; resample once; colour to working. Also used for photo backgrounds.
- `compose.rs`: an `Images` implementation that supplies the layers, and the band loop.
- `output.rs`: working → output per band, page split. `encode.rs`: JPEG, TIFF, PNG writers. `naming.rs`: names, safe characters, no collisions. `zip.rs`.
- `preflight.rs`: errors for missing originals and effective PPI below ½ the DPI; warnings for PPI below ⅔ the DPI, empty frames, text outside the safe area or in the gutter, photos used twice, spread count outside the preset's optional limits. Faces in the gutter come with Step 8.
- `run.rs`: parallel spreads within a memory budget (about 1 GB), cancellable; a manifest (`.pixalbum-export.json`) for resume; progress through `album-jobs` (`JobKind::Export`). `report.rs`: `export-report.txt` and `.json`.
- `examples/export_bench.rs`: a generated 40-spread 12 × 36 album, about 6 originals of 24 MP per spread, timed end to end.

## App, UI and MCP
- Tauri commands (`commands/export.rs`): `export_settings_get/set`, `export_preflight`, `export_start`, `export_open_folder`.
- Export page (`apps/desktop/src/pages/export/`): album picker; settings (format, quality, bit depth, profile with "Choose lab profile…", intent, DPI, spreads or pages, naming with a sample name, zip, all or selected spreads); folder with "Change…" (never driven in tests); "Check" lists the preflight issues, each opening the editor on that spread with the element selected; "Export" shows progress in the jobs UI, then "Show files" and the report. Palette: Export album, Check album, Show exports.
- MCP `deliver` (`action: preflight | export`, `album`, `range`, `dest?`): a compact issues table or a job id, about 300 tokens.

## Increments (each ends green)
0. Docs: this file, ACTION_PLAN link, licences, system-design §2 and §5, tech-stack.
1. Colour core: `album-export` skeleton, `profiles.rs`, Lab and ΔE00. Tests: Sharma vectors, round trips, built-in profiles parse back, Adobe RGB-compatible primaries. Proves lcms2 builds on Windows.
2. Photo layers: `source.rs`, `layer.rs`. Tests: placement against the crop cases; one resample (a layer equals a direct Lanczos resize of the same source rectangle, bit for bit); orientation; 16-bit sources.
3. Compositing: the `album-render` hook, half-float banded render, working-space tagging. Tests: banded equals whole; editor goldens unchanged; an sRGB export of the parity album matches the goldens (SSIM ≥ 0.995); with Adobe RGB a #FF0000 background reads back as sRGB #FF0000 (ΔE00 < 1).
4. Files: output, encode, naming, zip. Export goldens in `fixtures/render/export/` (low DPI, `UPDATE_GOLDENS=1`). Colour-target test: Lab patches in a tagged 16-bit source, exported to sRGB JPEG, sRGB TIFF16, Adobe RGB TIFF16 and P3 PNG16, read back through each file's own ICC, ΔE00 < 1. ICC and DPI read back from each format.
5. Preflight, with a test per check; optional preset limits.
6. Export run: `run.rs`, manifest and resume, report, `JobKind::Export`; Tauri commands and bindings; `export_bench`, tuned until 40 spreads take < 2 min.
7. UI and MCP: Export page, palette commands, `deliver`.
8. Check: in-app walkthrough on a scratch project (exports under `D:\personal\…`), reopen and resume; the lab test package; docs, STATUS, commit.

## Tasks
- [x] 0 Docs
- [x] 1 Colour core: `crates/album-export` with `profiles.rs` and `lab.rs`. lcms2 6.3 builds the bundled Little CMS 2.20 on Windows with MSVC (about 20 s). Built-in profiles made from published primaries and curves, written as ICC v2.1 (each fits one JPEG APP2 segment): "sRGB IEC61966-2.1", "Compatible with Adobe RGB (1998)" (gamma 563/256), "Display P3". `ColorProfile` (built-in or a read RGB ICC), `Intent` (relative colorimetric with black-point compensation, or perceptual), `Conversion` between pixel layouts (8/16-bit, half and full float, alpha passed through; shareable between threads), `to_lab` / `from_lab` (D50). Tests: the 34 Sharma ΔE00 pairs, D50 colorants of each space within 0.002, Adobe gamma, our sRGB vs Little CMS's own (ΔE00 < 0.05), white and black, sRGB round trips through Adobe RGB and P3 (< 0.001), identity, alpha, half floats, refusing non-RGB profiles.
- [x] 2 Photo layers: `source.rs` decodes originals read-only to RGB at 8 or 16 bits (8-bit widens exactly, 16-bit keeps every bit), with the embedded profile (unreadable, grey or CMYK profiles count as sRGB); `Sources` trait for the app. `layer.rs` plans each layer on `photo_placement`: straight frames cover exactly the device pixels they touch (snapped to whole pixels, never past the photo's rounded edge, only what is on the spread), rotated frames get at most twice the print resolution, or a whole-pixel copy when the photo has no more detail than that; also `effective_ppi`. `resample.rs` resizes the planned rectangle of the stored image once (Lanczos3, `fast_image_resize` crop), then turns the small result upright (cheaper than turning the original) as opaque RGBA, then converts it to the working space. Tests: the shared crop cases, whole-pixel placement at 300 DPI, bands, off-spread frames, rotated plans, bit-for-bit equal to a direct Lanczos resize, all 8 orientations equal to the `image` crate's, resizing before turning upright within 1 level of after, 16-bit detail, colour conversion.
- [x] 3 Compositing: `album-render` gains `Placed` layers (`Images::placed(frame id)`, `placed_background()`, default none): drawn 1:1 with nearest sampling when exact, else Mitchell cubic, inside the frame's clip; gradients interpolate in sRGB and textures run in sRGB (`with_working_color_space`), as in the editor, whatever the output space. Editor goldens are unchanged pixel for pixel. `spread.rs` makes a spread's layers (each original decoded once, photo profile → working space conversions cached), with effective PPI per use. `compose.rs`: `Working` (Skia colour space from our profile; sRGB is Skia's own), `bands` (surface ≤ a byte budget), `render_band` (RGBA half-float surface tagged with the working space, white page, `draw_spread` shifted to the band, read out as 8/16-bit or half floats). Tests (`tests/compose.rs`): sRGB export vs the 14 editor goldens; 7-row bands vs the whole spread; Adobe RGB and P3 vs sRGB through Lab; pure red in Adobe RGB reads back as sRGB red (ΔE00 < 1).
- [x] 4 Files and export goldens: `output.rs` (`Target`: built-in outputs read bands out at the file's depth with no conversion; a lab's profile composites in Adobe RGB, reads half floats and converts once with Little CMS; `render_picture`; `pages` splits at the fold with no bleed there). `encode.rs`: JPEG (`jpeg-encoder`, 4:4:4, optimised Huffman, JFIF DPI, ICC in APP2), TIFF 8/16-bit (none, LZW or Deflate with predictor; ICC tag, inch resolution), PNG 8/16-bit (iCCP, pHYs). `naming.rs`: preset pattern (`{album}`, `{spread:02}`, `{page}`), page suffix added when pages are split, Windows-safe names (reserved names, trailing dots, 120 characters), case-blind de-duplication. `zip.rs`: stored entries, zip64 when needed. Tests: each format reads back with its ICC, DPI and exact pixels (JPEG q100 within 3 levels; 4:4:4 checked in the frame header); export goldens in `fixtures/render/export/` at 4 px/mm (spread 3 as two pages, 4 rotated, 9 photo background, 10 text, 4 in Adobe RGB; SSIM ≥ 0.999); the lab-profile path equals Adobe RGB converted afterwards (max 2 levels, mean 0.08); colour target (24 Lab patches in a 16-bit Adobe RGB original → sRGB JPEG q98, sRGB TIFF16, Adobe RGB TIFF16, P3 PNG16, lab-profile TIFF16, read back through each file's profile): worst ΔE00 0.54 (JPEG, 8-bit) and 0.04–0.05 (16-bit).
- [x] 5 Preflight: `preflight.rs`, pure over the album, the export DPI and what the catalog knows of each photo (`PhotoFacts`: upright size, missing). Errors: missing originals (or no longer in the library), effective PPI below ½ the DPI. Warnings: PPI below ⅔ the DPI (crops and zooms count), empty frames, text whose box (rotated bounds) reaches past the safe area or into the gutter (two-page spreads, gutter > 0), photos printed more than once (each later use; hidden frames do not count), spread count outside the preset's limits. Issues carry spread index, element id and photo id for the UI, serialise for the app (`level`, `problem.kind`) and have a one-line `message()` for reports and MCP. Presets gain optional `minSpreads` / `maxSpreads` (unset in the built-ins, checked 1–1,000 with min ≤ max); specta now splits `Preset` into `Preset_Serialize` / `Preset_Deserialize`, imported as `Preset` like `Album` and `Spread`. Tests: one per check, the ½ and ⅔ boundaries, order, messages, JSON shape.
- [ ] 6 Export run and bench
- [ ] 7 UI and MCP
- [ ] 8 Check and lab test package

## Notes
- Export vs editor goldens: SSIM ≥ 0.995, except spreads with photos at ≥ 0.99 (spread 3: 0.9949). The editor shrinks photos with bilinear sampling and no mipmaps, which aliases at the goldens' 3 px/mm; export resamples once with Lanczos3. The pictures look the same.
- Band seams: photos, text, textures and gradients join exactly. Where a curve or a blurred shadow crosses a seam, Skia cuts it at the surface edge and edge pixels move a little (7-row bands: SSIM ≥ 0.9997 against the whole spread). Print bands are about 770 rows, so seams are few and the change is invisible at 300 DPI.
- Working spaces: opaque colours agree with sRGB to about ΔE00 0.1. Anti-aliased edges and see-through layers blend in the working space's own encoding, as in any colour-managed compositor: Adobe RGB mean ≤ 0.70, worst pixel 2.3 (the 55 % photo background); P3 smaller.
- Spread limits can be set only in a user preset's JSON for now; the custom-size form can offer them when a lab needs it.
- Credits: `jpeg-encoder`'s DCT carries the IJG licence, which asks for "This software is based in part on the work of the Independent JPEG Group." in the documentation. It goes in the licence notice / About box with the FreeType line (licenses.md, "Credits to show").
- Builds of `album-render` (and so `album-export`) here need `SKIA_BINARIES_URL` (see the step-05 Notes).
