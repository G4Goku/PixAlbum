# Licence register

**Rule:** MIT, Apache-2.0, BSD, ISC, Zlib and OFL (fonts) are fine. No GPL or AGPL in the shipped app. LGPL only as a separate process or dynamically linked (e.g. FFmpeg). For AI models, the *weights'* licence must allow commercial use; checking the code's licence is not enough.

## Planned AI models (verify each before shipping)
| Model | Use | Licence as found | Status |
|---|---|---|---|
| YuNet (OpenCV Zoo) | Face detection | MIT: the model directory's README says "All files in this directory are licensed under MIT License"; LICENSE © 2020 Shiqi Yu (read 2026-12-24) | Chosen for Step 7: `face_detection_yunet_2023mar.onnx`, fetched by `pnpm models:fetch` (not in git) |
| SFace (OpenCV Zoo) | Face embeddings, people clusters | Apache-2.0 (per OpenCV Zoo); training data not named | Candidate: confirm |
| MediaPipe Face Landmarker | Eyes open/closed, smile (blendshapes) | Apache-2.0 (MediaPipe) | Verify the model card; needs TFLite → ONNX conversion |
| SigLIP 2 / OpenCLIP | Image embeddings, moments, duplicates | Varies per checkpoint | Verify the chosen checkpoint |
| LAION aesthetic predictor v2 / Aesthetic Predictor v2.5 | Aesthetic score | Not confirmed | Verify; otherwise train our own small head on our own labels |
| Real-ESRGAN | Upscaling low-PPI photos | BSD-3-Clause | Verify the weights |
| BiRefNet | Background removal | MIT | Verify the weights |
| LaMa | Inpainting (v2) | Apache-2.0 | Verify |

## Avoid
| Item | Why |
|---|---|
| InsightFace pretrained models (buffalo_l, antelopev2, SCRFD weights) | Non-commercial research only; commercial use needs a paid licence |
| Ultralytics YOLO (v5/v8/11) | AGPL-3.0 |
| BRIA RMBG | Non-commercial licence |

## Libraries
Direct dependencies; versions as locked in `Cargo.lock` / `pnpm-lock.yaml`. Checked 2026-12-23 with `cargo metadata` and `pnpm licenses list`.

### Rust crates (shipped)
| Crate | Version | Licence | Notes |
|---|---|---|---|
| tauri, tauri-build | 2.13 / 2.8 | Apache-2.0 OR MIT | App shell |
| tauri-plugin-opener | 2.7 | Apache-2.0 OR MIT | Opens the log folder |
| tauri-plugin-dialog (+ rfd 0.18, MIT) | 2.9 | Apache-2.0 OR MIT | Native folder pickers |
| rusqlite (+ libsqlite3-sys 0.41, MIT) | 0.44 | MIT | Catalog database; bundles SQLite (public domain) |
| image (+ zune-jpeg 0.5, png 0.18, tiff 0.11, image-webp 0.2) | 0.25 | MIT OR Apache-2.0 (tiff: MIT; zune-jpeg: also Zlib) | Pure-Rust decoders: no NASM/CMake |
| moxcms (+ pxfm 0.2) | 0.8 | BSD-3-Clause OR Apache-2.0 | ICC → sRGB for previews; pure Rust |
| lcms2 (+ lcms2-sys 4.2, foreign-types 0.5; bytemuck 1.25 also direct) | 6.3 | MIT (foreign-types: MIT/Apache-2.0; bytemuck: Zlib OR Apache-2.0 OR MIT) | Export colour; lcms2-sys builds the bundled Little CMS 2.20 C source (MIT, © Marti Maria Saguer) |
| fast_image_resize | 6.2 | MIT OR Apache-2.0 | SIMD Lanczos resizing for previews and export layers |
| jpeg-encoder | 0.7 | (MIT OR Apache-2.0) AND IJG | Export JPEG (4:4:4, quality up to 100, ICC, DPI). Its forward DCT is ported from libjpeg (via mozjpeg), so the IJG part applies: see "Credits to show" below |
| tiff, png (direct) | 0.11 / 0.18 | MIT / MIT OR Apache-2.0 | Export TIFF (8/16-bit, LZW or Deflate) and PNG (8/16-bit), with ICC and DPI; already in the tree through image |
| zip (default features off; + typed-path 0.13, zeroize 1.9) | 9.10 | MIT (typed-path, zeroize: MIT OR Apache-2.0) | Optional export zip, stored entries only |
| kamadak-exif (+ mutate_once 0.1, BSD-2-Clause) | 0.6 | BSD-2-Clause | EXIF reading; its writer builds test photos |
| quick-xml | 0.43 | MIT | XMP rating, label, keywords |
| blake3 | 1.8 | CC0-1.0 OR Apache-2.0 | Photo fingerprints |
| tauri-plugin-single-instance | 2.5 | Apache-2.0 OR MIT | |
| tauri-specta | 2.0.0-rc.30 | MIT | Typed commands → TS bindings |
| specta, specta-typescript | 2.0.0-rc.29 / 0.0.16 | MIT | |
| serde, serde_json | 1.x | MIT OR Apache-2.0 | |
| thiserror | 2.x | MIT OR Apache-2.0 | |
| tracing, tracing-subscriber, tracing-appender | 0.1 / 0.3 / 0.2 | MIT | Logs |
| rmcp, rmcp-macros | 3.17 | Apache-2.0 | MCP server for Claude Code (Streamable HTTP, stateless) |
| schemars (+ schemars_derive, serde_derive_internals) | 1.2 | MIT (serde_derive_internals: MIT OR Apache-2.0) | Tool argument schemas, through rmcp |
| Also through rmcp: futures, rand 0.10 (+ chacha20, rand_core), sse-stream, pastey, ref-cast, tokio-stream, unicode-general-category | | MIT OR Apache-2.0 (tokio-stream: MIT; unicode-general-category: Apache-2.0) | |
| Also through rmcp: jiff (+ jiff-core, jiff-static), unicode-normalization (+ tinyvec) | | Unlicense OR MIT (used as MIT); (MIT OR Apache-2.0) AND Unicode-3.0; tinyvec: Zlib OR Apache-2.0 OR MIT | Unicode-3.0 is a permissive data licence |
| axum (+ axum-core; matchit: MIT AND BSD-3-Clause; httpdate) | 0.8 | MIT | Serves the MCP endpoint on 127.0.0.1, and a shared proof on the studio's network (Step 11.4) |
| tokio (+ tokio-macros) | 1.55 | MIT | Already under Tauri; the MCP server uses it directly |
| getrandom | 0.4 | MIT OR Apache-2.0 | The MCP token, the proof share's token |
| qrcode (default features off: no image crates) | 0.15 | MIT OR Apache-2.0 (read 2026-12-29) | The proof share's QR code, drawn as one SVG path in the UI (Step 11.4) |
| pdf-writer (+ itoa, memchr, ryu, bitflags) | 0.16 | MIT OR Apache-2.0 (ryu: Apache-2.0 OR BSL-1.0; memchr: Unlicense OR MIT) | PDF/X-4 export (typst's step-by-step writer) |
| skia-safe, skia-bindings | 0.153 | MIT | Export renderer (`album-render`: Step 5 parity, Step 6 export) and contact-sheet PDFs (its PDF writer, Step 11.6). Downloads prebuilt Skia binaries, which bundle Skia and its libraries (see "Skia and CanvasKit" below) |

### Rust dev-only (tests, not shipped)
| Crate | Version | Licence |
|---|---|---|
| tempfile | 3.27 | MIT OR Apache-2.0 |
| insta (+ similar, console, encode_unicode, portable-atomic) | 1.49 | Apache-2.0 (similar: Apache-2.0; console: MIT; others MIT OR Apache-2.0) |
| tower (util) | 0.5 | MIT |
| lopdf (default features off; + nom, weezl, flate2, encoding_rs, md-5, sha2, aes, cbc and others) | 0.48 | MIT (nom: MIT; encoding_rs: (Apache-2.0 OR MIT) AND BSD-3-Clause; brotli-decompressor: BSD-3-Clause/MIT; the rest MIT OR Apache-2.0) | Reads our PDFs back in the PDF/X-4 check and the contact-sheet tests |

### JS packages (UI, bundled)
| Package | Version | Licence | Notes |
|---|---|---|---|
| react, react-dom | 19.3 | MIT | |
| @tauri-apps/api | 2.13 | Apache-2.0 OR MIT | |
| @tauri-apps/plugin-dialog | 2.9 | Apache-2.0 OR MIT | Folder pickers |
| cmdk | 1.1 | MIT | Command palette |
| zustand | 5.1 | MIT | UI state |
| @tanstack/react-virtual (+ @tanstack/virtual-core) | 3.15 | MIT | Virtual photo grid and filmstrip |
| lucide-react | 1.95 | ISC | Icons |
| @fontsource/poppins | 5.3 | OFL-1.1 | Brand font |
| canvaskit-wasm | 0.42 | BSD-3-Clause | Editor canvas (Skia in WebAssembly), through `@pixalbum/renderer`; bundles the libraries below |

### JS dev tools (not shipped)
| Package | Version | Licence |
|---|---|---|
| @tauri-apps/cli | 2.13 | Apache-2.0 OR MIT |
| vite, @vitejs/plugin-react | 8.4 / 6.3 | MIT |
| tailwindcss, @tailwindcss/vite | 4.3 | MIT |
| typescript | 6.0 | Apache-2.0 |
| @biomejs/biome | 2.6 | MIT OR Apache-2.0 |
| vitest | 5.1 | MIT |

### Skia and CanvasKit (bundled inside skia-bindings and canvaskit-wasm)
Skia itself is BSD-3-Clause. Its builds include third-party libraries, all permissive:
- HarfBuzz: MIT ("Old MIT");
- ICU and its data: Unicode-3.0;
- FreeType: FreeType License (FTL), BSD-style; we use it under FTL, not its GPL-2.0 option. FTL asks for a credit line in the documentation, for the About box: "Portions of this software are copyright © The FreeType Project (www.freetype.org). All rights reserved.";
- libpng: libpng licence; zlib: Zlib; expat: MIT; libjpeg-turbo: IJG and BSD-3-Clause; libwebp: BSD-3-Clause; Wuffs: Apache-2.0.

Check the binaries' licence files again when either version changes.

### Credits to show (About box and the licence notice)
Shown in Help → About (`apps/desktop/src/lib/help.ts` `REQUIRED_CREDITS`, word for word; `help.test.ts` checks them against the lines below), with the OFL font families and the main licences.
- FreeType (inside Skia): "Portions of this software are copyright © The FreeType Project (www.freetype.org). All rights reserved."
- IJG (jpeg-encoder's DCT): "This software is based in part on the work of the Independent JPEG Group."

### Looks (bundled, Step 10.2a)
The six built-in looks in `assets/looks/` (.cube LUTs and `looks.json`) are our own: `crates/album-doc/examples/make_looks.rs` computes them from simple colour functions. No third-party LUTs are bundled. Looks a user imports (10.2b) stay in their project.

### Fonts (bundled, Step 5)
All SIL Open Font License 1.1 and shipped unmodified. The files are Google Fonts' static instances; each family's `OFL.txt` (from the google/fonts repository) sits next to its files in `assets/fonts/`, and `assets/fonts/fonts.json` lists the files. 38 files, 6.2 MB. Lora and Playfair Display reserve their names, which only matters for modified versions.

| Family | Faces | Copyright (from its OFL.txt) |
|---|---|---|
| Playfair Display | 400, 400i, 700, 700i | 2017 The Playfair Display Project Authors |
| Cormorant Garamond | 400, 400i, 700, 700i | 2015 the Cormorant Project Authors |
| Lora | 400, 400i, 700, 700i | 2011 The Lora Project Authors |
| Montserrat | 400, 400i, 700, 700i | 2024 The Montserrat.Git Project Authors |
| Poppins | 400, 400i, 700, 700i | 2020 The Poppins Project Authors |
| Great Vibes | 400 | 2015 The Great Vibes Pro Project Authors |
| Allura | 400 | 2010 The Allura Project Authors |
| Noto Sans Malayalam, Tamil, Devanagari, Telugu, Kannada, Bengali, Gujarati, Gurmukhi | 400, 700 | 2022 The Noto Project Authors |

### Transitive dependencies to note
No GPL or AGPL anywhere in the tree.
- `r-efi` offers MIT OR Apache-2.0 OR LGPL-2.1; we take MIT/Apache.
- MPL-2.0 (file-level copyleft; fine to ship unmodified, and any changes to those files must stay open): `cssparser`, `cssparser-macros`, `selectors`, `dtoa-short`, `option-ext` (Rust, via Tauri). Also `lightningcss`, a dev-only build tool that Tailwind uses.
- Unicode-3.0 (ICU data crates), BlueOak-1.0.0 (`graceful-fs`, dev-only), 0BSD, CC0, BSD-3-Clause AND MIT (`brotli`, via Tauri): permissive.
- Re-checked 2026-12-23 after adding rusqlite and the dialog plugin (447 external crates), and again after the import crates (image, kamadak-exif, quick-xml, blake3: 470 external crates). New since then: BSD-2-Clause (`kamadak-exif`, `mutate_once`) and BSD-3-Clause OR Apache-2.0 (`moxcms`, `pxfm`), all permissive. Adding fast_image_resize (473 crates) brought only MIT OR Apache-2.0 crates.
- Re-checked after adding skia-safe 0.153.3 (519 external crates): its build-time helpers are bindgen (BSD-3-Clause), clang-sys (Apache-2.0), target-lexicon (Apache-2.0 WITH LLVM-exception), tar, flate2, toml (MIT OR Apache-2.0); none ship in the app. No GPL or AGPL.
- Step 6: lcms2, lcms2-sys (MIT) and Little CMS 2.20 itself (MIT, compiled in from lcms2-sys's vendored source); foreign-types (MIT/Apache-2.0), bytemuck (Zlib OR Apache-2.0 OR MIT), dunce (build-time, CC0-1.0 OR MIT-0 OR Apache-2.0). Encoders: jpeg-encoder ((MIT OR Apache-2.0) AND IJG), zip (MIT) with typed-path and zeroize (MIT OR Apache-2.0); zip's `nix` and `cfg_aliases` (MIT) build only on Unix. No GPL or AGPL.
- 10.8: pdf-writer and its four crates are MIT OR Apache-2.0 (ryu also BSL-1.0, memchr also Unlicense); lopdf is dev-only, its tree MIT, Apache-2.0, BSD-3-Clause, Zlib and Unicode-3.0 (checked with `cargo metadata`). No GPL or AGPL.
- Re-run the check when dependencies change: `cargo metadata --format-version 1` (group by `license`) and `pnpm licenses list -r`.

## Sources
- [OpenCV Zoo](https://github.com/opencv/opencv_zoo)
- [InsightFace on PyPI (model licence)](https://pypi.org/project/insightface/)
- [Aesthetic Predictor v2.5](https://github.com/discus0434/aesthetic-predictor-v2-5)
