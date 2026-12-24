# System design

## 1. Big picture
```
┌──────────────────────────── Desktop app (Tauri 2) ─────────────────────────────┐
│ UI: React + TypeScript                                                         │
│   Library · Cull · Story · Design (CanvasKit canvas) · Export · Settings       │
│        │ typed commands + events (tauri-specta)     ▲ pxa:// image protocol    │
│ ───────┼────────────────────────────────────────────┼───────────────────────── │
│ Rust core crates                                                               │
│   album-core     shared types: errors, app info, logging                       │
│   album-doc      album documents, presets, edits + undo history, versions      │
│   album-catalog  project bundle, SQLite catalog, filter language               │
│   album-imaging  formats, metadata, decode, ICC colour, resize, previews       │
│   album-library  import, previews, marking + undo, time sync, relink           │
│   album-ai       ONNX models, scores, clusters                                 │
│   album-layout   templates, scoring, Auto Build                                │
│   album-render   Skia compositor (export, contact sheets)                      │
│   album-export   encoders, PDF/PSD writers, presets, preflight                 │
│   album-jobs     background job queue                                          │
│   album-mcp      MCP server  ◄── Claude Code (HTTP 127.0.0.1 or stdio)         │
└────────────────────────────────────────────────────────────────────────────────┘
        │ read-only                               │ read/write
  Original photos (any folder)          Project bundle · caches · AI models
```

## 2. Repository layout (created in Step 2)
```
apps/desktop/         Tauri app: src-tauri/ (thin command layer) + src/ (React UI)
apps/cli/             headless CLI: import, analyze, build, export, `mcp` (stdio)
crates/album-*/       Rust core crates listed above (album-export: the export pipeline, Step 6;
                      album-layout and album-ai: templates, Auto Build and faces, Step 7)
packages/renderer/    TS CanvasKit renderer (mirrors crates/album-render)
packages/bindings/    generated TS types and commands (tauri-specta)
assets/               fonts/ (OFL files + fonts.json), shaders/ (SkSL shared by both renderers),
                      ornaments, templates, styles, blueprints, presets
fixtures/             small test photos, golden renders (large sets stay out of git)
models/               downloaded ONNX models (gitignored)
docs/                 plans, specs, step files
```

## 3. Data model (Rust structs, mirrored to TS)
- **Photo**: id, path, fingerprint, width, height, orientation, captured_at (after camera sync), camera, rating, label, flags, tags.
- **Analysis**: sharpness, exposure, noise, faces, aesthetic, taste, duplicate group, moment tags, keep_score, reasons.
- **Face**: photo, box, landmarks, eyes_open, smile, sharpness, person.
- **Person**: id, name, role (bride, groom, family…), VIP flag.
- **Chapter**: id, title, time range, blueprint chapter.
- **Album**: id, preset, cover, spreads, style, schema version.
- **Spread**: id, pages (1 or 2), background, elements, template ref, chapter.
- **Element**: PhotoFrame (rect, rotation, photo, crop in photo space, adjustments, border, radius, shadow, mask) · Text · Shape · Ornament.

Geometry is stored in millimetres relative to the spread's trim box. Pixels exist only at render time.
An album embeds a full copy of its preset; ids are per-album numbers. Changes are `Edit` values (data) whose inverses are computed when applied: the same edits drive the UI, undo and (from Step 9) MCP.

## 4. Project bundle
```
Anu-Rahul-Wedding.pxa/          a folder (zipped only for transfer)
  project.json                  manifest: version, albums, settings, brief
  albums/<id>.json              album documents (diff-friendly JSON)
  albums/<id>.history.json      last 100 undo steps, stamped with the album revision
  catalog.sqlite                photos, metadata, analysis, people, chapters
  snapshots/<id>/<ms>-<auto|manual>.json   album versions (plain JSON)
  assets/                       fonts, ornaments and backgrounds used by this project
```
- **Caches** (thumbnails, proxies, embeddings) live in the app cache folder, keyed by fingerprint. They are safe to delete and are rebuilt on demand.
- **Originals** are referenced by absolute path, a path relative to the bundle, and a fingerprint (size, mtime, hash of the first and last blocks), so moved files can be relinked.

## 5. Pipelines
**Import:** scan → fingerprint → EXIF/XMP → embedded preview (instant) → catalog row → queue proxies (256 px thumbnail, 2048 px sRGB proxy) → queue Stage A analysis.

**Analysis** (background, cancellable, resumable):
- Stage A, CPU, during import: sharpness, exposure, perceptual hash, time clusters.
- Stage B, ONNX on GPU if available: faces → eyes/smile → face embeddings → people clusters; image embeddings → duplicates, moment tags, aesthetic score.
- Stage C, personal: the taste model updates from your picks and rejects. `keep_score` = weighted blend, with reasons.

**Layout:** ordered picks + chapters + preset + style + pacing → candidate layouts (templates + generated) → score (crop loss, faces cut, faces in gutter, balance, variety, chapter fit) → best + alternatives. Deterministic for a given seed.

**Export — the original-quality contract:**
1. Never write to originals; exports go to a folder you choose.
2. Decode the original at full precision (8/16-bit) and apply EXIF orientation.
3. Colour: embedded ICC (or sRGB if none) → working space via LittleCMS, with black-point compensation. The working space is the output's RGB space (sRGB default; Adobe RGB-compatible or Display P3), and Adobe RGB-compatible when exporting through a lab ICC. Document colours and textures are sRGB, as in the editor; the Skia surface is tagged with the working space and converts them, so an sRGB export matches the editor exactly.
4. Resample exactly once from the original crop to the target pixel size (Lanczos3). Rotated frames use high-quality cubic sampling from a source pre-scaled to at most 2× the target.
5. Composite in Skia on a 16-bit float surface: photos, backgrounds, text, ornaments, shadows. Photo layers are already at device size and draw 1:1 at whole pixels inside their frame's clip, so they are never resampled twice.
6. Convert once to the output profile (sRGB, Adobe RGB, lab ICC or CMYK).
7. Encode once: JPEG 4:4:4 (quality 95–100) with ICC + DPI; TIFF 8/16-bit; PDF/X with trim and bleed boxes.
8. Very large sheets render in horizontal bands streamed to the encoder, so memory stays bounded.
9. Export report: effective PPI per photo, warnings, profile used, file checksums.

**Editor ↔ export parity:**
- The UI draws proxies with CanvasKit; export draws originals with skia-safe. Both use the same engine, the same bundled fonts, and the same SkSL shaders (photo adjustments compiled to 3D LUTs).
- Text is laid out with Skia Paragraph on both sides, which handles Indic shaping (HarfBuzz + ICU).
- Both renderers follow one written specification (drawing order, crop maths, text units) in `docs/steps/step-05-editor.md`; the crop maths share a case table (`fixtures/render/crop-cases.json`).
- Parity test: skia-safe renders reference PNGs from fixture documents into `fixtures/render/` (refreshed with `UPDATE_GOLDENS=1`). `cargo test -p album-render` checks skia-safe against them and Vitest checks CanvasKit (Node, CPU raster) against the same files, using SSIM (our own small implementation; `dssim` is AGPL). The goldens also serve export golden-image tests.
- Versions: `canvaskit-wasm` and `skia-safe` are pinned to the nearest Skia milestones available (CanvasKit releases are irregular); the parity test catches drift.

## 6. Concurrency & jobs
- tokio for IO and IPC; a rayon pool for CPU work; one ONNX session pool per model with a GPU queue.
- Job priority: interactive > visible thumbnails > proxies > analysis > export. Jobs report progress, can be cancelled, and resume after a restart.

## 7. Performance budgets (8-core CPU, 16 GB RAM, mid-range GPU)
| Operation | Target |
|---|---|
| Cold start to usable | < 2 s |
| Import 2,000 × 24 MP JPEG: first thumbnails | < 3 s |
| …all proxies ready | < 2 min |
| Grid scrolling with 10k photos | 60 fps |
| Editor with 30 photos on a spread | 60 fps |
| AI analysis | ≥ 15 photos/s on GPU, ≥ 4 photos/s on CPU |
| Auto Build: 400 photos → 30 spreads | < 5 s |
| Export 40 spreads, 12×36 at 300 DPI, JPEG | < 2 min |
| RAM with a 5,000-photo project | < 1.5 GB |

## 8. Security & privacy
- No network calls except opt-in ones: update checks and model downloads (pinned SHA-256).
- The MCP server binds to 127.0.0.1 only, on a random port with a bearer token; stdio mode needs no port.
- Tauri capabilities limit the UI to declared commands; file access is scoped to folders you choose.
- No telemetry by default.

## 9. Testing strategy
- Unit and property tests for layout math (no face cut, frames inside the safe area).
- Golden-image tests for export (fixed fixtures, DSSIM thresholds) and ΔE checks against a colour target.
- Parity tests (editor vs export).
- Benchmarks (criterion) for decode, resize and export; CI warns when a budget is missed.
- End-to-end smoke test: import → Auto Build → export.
- AI evaluation set: ~500 labelled photos (blinks, blur, duplicates) to track precision and recall.
