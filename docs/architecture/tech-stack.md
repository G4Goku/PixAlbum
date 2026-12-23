# Tech stack (ADR-001)

Status: accepted 2026-12-23. Revisit only if one of the risks below becomes real.

## Decision
**Tauri 2 desktop shell + Rust core + React/TypeScript UI.** Skia is the single rendering engine (CanvasKit in the UI, skia-safe for export), ONNX Runtime runs local AI, SQLite holds the catalog, and an MCP server runs inside the app.

## Why this fits an album maker
- **The heavy work is pixels and models.** Decoding thousands of 24–60 MP photos, building proxies, AI scoring and 40–100 MP exports all run natively in Rust: multi-threaded, predictable memory, no garbage-collector pauses, no separate native-addon runtime.
- **One core, three front doors.** The same Rust crates power the GUI, a headless CLI (batch export, CI tests) and the MCP server Claude Code talks to.
- **What you see is what prints.** The editor (CanvasKit = Skia compiled to WebAssembly) and the exporter (skia-safe = native Skia) share the engine, the bundled fonts and the shader code.
- **Light next to Lightroom and Photoshop.** Tauri uses the system WebView (WebView2 on Windows, WebKit on macOS) instead of bundling Chromium. The app shell is tens of MB; AI models download on demand.
- **Good for Claude Code.** Rust, React and TypeScript are mainstream and strongly typed, with fast feedback from `cargo check`, `tsc` and tests.

## Stack by layer
| Layer | Choice | Notes |
|---|---|---|
| Desktop shell | Tauri 2 | Plugins: single-instance, updater, dialog, fs, opener (Photoshop round-trip) |
| Core language | Rust (stable), Cargo workspace | tokio (IO), rayon (CPU), thiserror, tracing |
| Rust ⇄ TS types | tauri-specta + specta | Rust types and commands generate TS bindings, so the two sides cannot drift apart |
| UI | React 19 + TypeScript (strict) + Vite | |
| Styling | Tailwind CSS v4, shadcn/ui (Radix), Lucide icons, Motion | Dark, photo-neutral theme + brand accents |
| UI state | Zustand, TanStack Query, TanStack Virtual, cmdk | Virtual grids for 10k+ photos; command palette |
| Editor canvas | CanvasKit (`canvaskit-wasm`, WebGL) + React/SVG overlay for handles and guides | Same engine as export |
| Export renderer | skia-safe (CPU raster, RGBA 16-bit float) | Banded rendering for very large sheets |
| Decode / encode | `image` (pure Rust: zune-jpeg, `png`, `tiff`, `image-webp`) to decode; `jpeg-encoder` (4:4:4, quality up to 100, ICC + DPI), `tiff`, `png` to encode; HEIC via libheif (optional, deferred) | Pure Rust, no NASM/CMake; replaces the planned libjpeg-turbo |
| Resampling | `fast_image_resize` (SIMD Lanczos3; 8/16-bit/float) | |
| Colour management | `lcms2` (LittleCMS, bundled C source) for export; `moxcms` (pure Rust) for previews | Export: ICC in/out, rendering intents with black-point compensation, built-in profiles; later soft-proof and CMYK |
| Metadata | `kamadak-exif` (EXIF), `quick-xml` (XMP) | |
| RAW | Embedded JPEG previews (P1); LibRaw under its CDDL licence option (P2) | |
| AI runtime | ONNX Runtime via `ort` | DirectML (Windows), CoreML (macOS), CPU fallback |
| Classic vision | Own Rust code + `imageproc` | Sharpness (Laplacian), histograms, perceptual hash |
| Database | SQLite via `rusqlite` (bundled, WAL, FTS5) | One database per project |
| PDF | `pdf-writer` | PDF/X trim and bleed boxes, output intents |
| PSD | Own writer (layered RGB 8/16-bit, PSB for large) | No mature Rust writer exists |
| MCP | `rmcp` (official Rust SDK) | Streamable HTTP on 127.0.0.1 + stdio |
| File watching | `notify` | Auto-refresh after Photoshop edits |
| Fonts | Bundled OFL fonts, incl. Noto families for Indic scripts | Same font files in editor and export |
| Tests | `cargo test`, `insta` (snapshots), `dssim` (perceptual image diff), `criterion`; Vitest; Playwright | |
| Lint / format | rustfmt, clippy, Biome | |
| CI / release | GitHub Actions + tauri-action; NSIS/MSI (Windows), DMG (macOS); Tauri updater; code signing | |
| Video (P1) | FFmpeg (LGPL build) as an external process | Flip-through video, slideshows |

Exact versions are pinned when the project is created (Step 2), and recorded in the lockfiles.

## Alternatives considered
| Option | Verdict |
|---|---|
| Electron + Node (sharp, onnxruntime-node, @napi-rs/canvas) | Fastest start, one language. Rejected because it bundles Chromium (~100 MB more, higher idle RAM), heavy work still needs native addons, and there is no single native core for the CLI and MCP. **Fallback** if Rust slows us down too much: the React UI and the TS renderer carry over unchanged. |
| Qt 6 (C++ or PySide) | Great native performance, but slower UI iteration, harder to make a modern stylish UI, and Python packaging is painful. |
| Flutter desktop | Good UI and Skia-based, but a weak ecosystem for colour management, PDF/X, ONNX and MCP. |
| .NET (Avalonia / WinUI) | Strong on Windows; weaker cross-platform UI and imaging ecosystem. |
| Web / cloud app | Conflicts with local-first, original-quality and offline-AI goals. Possible later for proofing only. |

## Risks and mitigations
| Risk | Mitigation |
|---|---|
| Rust learning curve and compile times | Small crates, `cargo check -p <crate>`, sccache; keep UI logic in TS |
| WebView differences (WebView2 vs WebKit) | Test UI on both; the editor draws with CanvasKit, not CSS |
| `ort` 2.0 is still a release candidate | Pin the exact version; CPU fallback; models behind one trait |
| `rmcp` is newer than the TS/Python MCP SDKs | MCP layer is a thin adapter over core APIs with contract tests, so it can be swapped |
| Skia version drift between CanvasKit and skia-safe | Pin both to the same Skia milestone; parity tests in CI |
| AI model licences | Commercial-safe weights only; [licence register](licenses.md) |

## Windows development setup (done in Step 2)
1. Microsoft C++ Build Tools with "Desktop development with C++" (MSVC + Windows SDK).
2. Rust via rustup (stable, `x86_64-pc-windows-msvc`).
3. Node.js LTS + pnpm (`corepack enable`). Node is already installed on this machine.
4. WebView2 runtime (preinstalled on Windows 11).
5. Git (installed) and GitHub CLI; optional: sccache.
