# CLAUDE.md

PixAlbum: a local-first desktop app for print-ready event albums. Tauri 2 + Rust core + React/TypeScript UI; Skia rendering (CanvasKit in the UI, skia-safe for export); ONNX Runtime for AI; SQLite; an MCP server for Claude Code.

## Start of every session

1. Read `docs/STATUS.md` (current step, next task).
2. Read only the current step's section of `docs/ACTION_PLAN.md`, and its file in `docs/steps/` if one exists. If it does not exist yet, write it first from the plan.
3. Open other docs only when the task needs them:
   - `docs/architecture/`: tech-stack, system-design, mcp-design, licenses
   - `docs/product/`: feature-spec, events-and-templates
   - `docs/research/market-research.md`: background, rarely needed

## Rules

- Work one step at a time, in small increments that end green (builds and tests pass).
- Use plan mode for changes touching more than 3 files or adding a dependency.
- Originals are read-only. Never write to user photos or their folders (XMP sidecar write-back only when that setting is on).
- Export-path changes need golden-image tests. Editor rendering changes need a parity test.
- New dependency: check its licence (MIT, Apache-2.0, BSD, ISC, Zlib, OFL are OK; no GPL/AGPL; AI weights must allow commercial use) and add it to `docs/architecture/licenses.md`.
- Keep source files under ~400 lines, one responsibility per module.
- Never copy third-party templates, UI art or branding.
- End of session: update `docs/STATUS.md` (≤ 15 lines: done / next / blockers) and tick boxes in the step file.

## Token hygiene

- Search with `rg` and narrow globs; read files in ranges; never dump large JSON, logs or binary files.
- Never read: `target/`, `node_modules/`, `dist/`, `models/`, `fixtures/photos/`, `*.onnx`, cache folders.
- Use scoped commands: `cargo check -p <crate>`, `cargo test -p <crate> <filter> -q`, `pnpm -F <pkg> test`.
- Once the app's MCP tools exist (Step 3+), use them to inspect app state instead of reading databases or logs.
- `/clear` between unrelated tasks.

## Commands

Windows: if `cargo` is not found, prefix with `$env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH";`.

| Task | Command |
|---|---|
| Run the app (dev) | `pnpm dev` |
| All JS checks (biome + tsc + vitest) | `pnpm check` |
| Format everything | `pnpm fmt` |
| UI tests only | `pnpm -F @pixalbum/desktop test` |
| Typecheck UI | `pnpm -F @pixalbum/desktop typecheck` |
| Rust check / lint | `cargo check -p <crate>` · `cargo clippy --workspace --all-targets -- -D warnings` |
| Rust tests | `cargo test -p <crate> <filter> -q` |
| Regenerate TS bindings | `cargo test -p pixalbum export_ts_bindings -q` (debug `pnpm dev` also does it) |
| Copy splash from brand | `pnpm splash:sync` |
| Dev exports to a scratch folder (debug builds only) | `$env:PIXALBUM_EXPORTS_DIR="D:\…"; pnpm dev` |
| Proof share on loopback only, no firewall prompt (debug builds only) | `$env:PIXALBUM_SHARE_HOST="127.0.0.1"; pnpm dev` |
| Release build + installer | `pnpm build` (= `tauri build`) |

Crates: `album-core`, `album-catalog`, `album-doc`, `album-export`, `album-jobs`, `album-layout`, `album-imaging`, `album-library`, `album-mcp`, `album-proof`, `album-render`, `pixalbum` (the Tauri app). JS packages: `@pixalbum/desktop`, `@pixalbum/bindings`, `@pixalbum/renderer`.

## Repo map

```
apps/desktop/            React UI (Vite, Tailwind v4, cmdk, Zustand)
  src/components/        Sidebar, StatusBar, CommandPalette, SettingsDialog (+ XmpSetting, StudioSetting, ClaudeCodeSetting), HelpDialog (+ HelpShortcuts; F1), Dialog (`data-autofocus`), Choice (Choice/Field/Section form rows), EmptyPage, PageHeader, Toast, Logo
  src/pages/library/     Library: project start, import intro, toolbar, virtual grid, loupe, compare, filmstrip, keys
  src/pages/cull/        Cull: CullPage (rail beside the Library grid, loupe, compare), CullRail (buckets with counts, checking progress), CullActions (Reject these N / Pick the best N)
  src/pages/export/      Export: album chooser, settings form, print sheet (size, pixels, sample names), check list (opens the editor on an issue), export progress and Show files, ProofPanel (client proofs) + ShareCard (LAN share: QR, link, Stop sharing) + ProofComments (import a client's comments, files imported, the album approval) + useClientAnswers (the client's answers, reloaded on import and edits; CheckList's "Not approved" note)
  src/pages/design/      Design: album list, album editor (spread grid, pointer drag), New album wizard (event, size, custom size, style, start: empty or Auto Build), Auto Build dialog (AutoBuildForm, BuildPreview), ReflowDialog (copy at another size, with WizardSize's SizePicker), versions dialog, keys
  src/pages/design/editor/ Spread editor: SpreadEditor (bar), EditorStage (rulers, wheel/pan), EditorCanvas (WebGL, CanvasKit), GuidesOverlay, SelectionOverlay (handles, marquee, smart guides), useCanvasPointer (select, move, resize, rotate, draw), ToolRail, RightPanel (Arrange/Layouts/Comments tabs), CommentsPanel + CommentPins (client comments, numbered pins, the spread's approval state) + CompareDialog (then and now), LayoutsPanel + LayoutCard (suggested layouts), ArrangePanel + useSpacing + PhotoSection + StyleSection + ShadowSection + OrderSection + PanelCheck, AdjustSection (photo adjustments, look chips and amount), MaskSection (shape and fade) + BlendField, FoilField (finish: colour or foil), CoverSection (paper, spine, lab sizes), ProofOverlay + ProofBar (soft-proof), LeftPanel (Photos/Ornaments/Layers tabs), LayersPanel, PhotosPanel + PhotoDragGhost, OrnamentsPanel (packs, click or drag), CropOverlay + useCropPointer, TextEditor (typing over a box), TextSection + FontPicker, BackgroundSection + useSwatches, ColorField, PanelSlider, SpreadStrip, useEditorKeys + elementKeys, useSpreadCommands (palette)
  src/lib/editor/        Editor helpers: viewport (zoom/pan), rulers, guides, needs (image sizes), imageCache (GPU textures), thumbs (strip), geometry, hit, transform, drag (move step), snap, align, reflow (gap/margin), create, photos (usage, fill, swap), crop, fonts (which files to load, CSS faces), swatches (median cut), layers (rows, drop spots, group/ungroup), style (copy a look), adjust (photo adjustments), mask (shape, fade, brush edge, blend), ornaments (packs, new ornament size and place, finishes), looks (built-in looks loaded on first use), benchScene (canvas bench scene)
  src/lib/               cover (the cover view, its parts, spine text), proof (widths, gamut text), pages, palette, help (shortcut tables, credits), shortcuts, Tauri calls (app.ts), selection, filter chips, grid layout, claudeCode (command masking, Claude change notes), cull (buckets as filters, best by score, reason words, palette), scrollBench (grid frame times), layouts (suggestion key, card geometry), autoBuild (form, title from blueprint fields, preview lines), album (sizes, custom presets, spread moves, `sameSize`, `copyName`), albumWizard, paletteDesign, paletteSpread, paletteExport, exportSettings (file names as naming.rs, pixel sizes, spread ranges, issue texts, settings check), keys (shared key guard), canvaskit (loader), comments (numbering, counts, next spread, pin place, frame under a pin, state lines, strip marks, the "Not approved" note)
  src/store/             Zustand stores: ui, project, sample (make and open the sample project), jobs, library (import), photos (list, scope, selection, view), cull (bucket, counts, reject listed, pick best), marks (undo/redo, toast), files (missing check, relink), album (open album, selection, save state, versions, Claude Code changes), albumEvents (saver and Claude Code events), editor (open spread, view, guides), elements (selection, tool, live preview, nudge), photoList (editor's photos), photoDrag, framePhotos (place, swap, fit), crop (crop mode), textEdit (typing in a box), ornaments (add or drag an ornament), style (inspector changes with preview), background (spread background with preview), layers (panel tab, group, lock, hide, reorder), clipboard (copy/paste of elements and style), layouts (right tab, suggestions, apply/save/remove a layout), autoBuild (form, blueprints, debounced preview, build), reflow (copy at another size), cover (add, open, remove, lab sizes), proof (soft-proof on, marks, paper, latest proof), looks (project looks: import, remove), exportPage (settings, check, start, folder and lab profile pickers), proofs (client proof rounds, make, show folder), share (the proof shared on the network), comments (client comments: import, done, picked, Next; spread states, album approval, compare), canvasBench (palette "Measure canvas dragging")
  src/styles/theme.css   Brand tokens (@theme)
  public/splash.html     Copied from brand/splash (do not edit here)
  src-tauri/             Tauri app crate `pixalbum`: lib.rs (setup, command/event list), commands/{app,project,sample,jobs,library,photos,marks,cameras,files,mcp,albums,album_versions,layouts,build,reflow,export,looks,proof,client_proof,client_comments,client_status,proof_compare,share}.rs (share: start and stop sharing the latest proof on the network, its URL and QR path; client_proof: make a proof, its rounds, show its folder; client_comments: import a comments file, the comments as the album stands, done marks; client_status: spread states and the album approval for the UI and MCP; proof_compare: a spread then and now, served at `pxa://…/compare/<token>`) (proof: the editor's soft-proof, served at `pxa://…/proof/<token>`), mcp.rs (MCP server start/stop, AppHost), design.rs (Claude opens, builds, edits and undoes albums; AlbumChangedEvent), sheet.rs (contact sheets from the preview cache), deliver.rs (albums, preflight and export for MCP `deliver`), events.rs, protocol.rs (pxa://, the bundle's `look/<id>`), state.rs, splash.rs
crates/album-core/       Shared core: error (IpcError), info (AppInfo), logging, crash (panic hook: crash.log in the log folder)
crates/album-catalog/    Project bundle (.pxa), SQLite catalog + migrations (0002: photo checks, analysis.rs), recent projects, app settings, marks, filter language (filter.rs), photo list/details, layout facts and Auto Build rows (query.rs), MCP rows and counts (rows.rs), camera times (cameras.rs), missing files + relink + export sources (files.rs), file-name lists (names.rs)
crates/album-doc/        Album documents: model (albums, spreads, elements), adjust (photo adjustments), mask (frame shapes, fades, brush edges, blend modes), ornament (ornament catalogue `assets/ornaments/`, foils; `examples/make_ornaments` writes it), check (element checks), look (.cube LUTs, built-in looks; `examples/make_looks` writes `assets/looks/`), looks (`Looks`: built-ins + a project's `looks/`, `slug_id`), print presets (`assets/presets/builtin.json`) + user presets, event/style catalogs (`assets/`), font catalog (fonts.rs), edits with undo (edit.rs, edit_spreads.rs, edit_layout.rs, edit_cover.rs, history.rs, session.rs), cover (cover.rs: photo-wrap cover, papers from `assets/covers/`, spine, cover view, `refit`), store in the bundle (atomic writes, saved history, recovery), versions (`version_album` reads one), background saver, schema migrations + fixture
crates/album-export/     Print export (Step 6): profiles (built-in ICC, LittleCMS conversions), lab (Lab, ΔE00), source (decode originals, `Sources`), layer (layer plans, effective PPI), resample (one Lanczos3 resample, upright, to working space), spread (a spread's layers for `album-render`'s `Placed` hook), compose (working space, bands, half-float band render), output (output profile, pages), encode (JPEG/TIFF/PNG with ICC and DPI), naming (file names), zip, preflight (errors and warnings before export), cover (the cover's file and checks), proof (soft-proofing: `Proofer`, gamut marks), pdf (PDF/X-4 files streamed from JPEG page parts), printer (`printer_icc`: the output intent's printer-class profile), run_pdf (the album's and the cover's PDFs from parts in `pdf-pages/`; `tests/support/pdfx.rs` checks PDF/X-4 with lopdf), tone (colour-consistency check: each frame's Lab as it prints, outliers on a spread), settings (per album in the bundle), manifest (resume), run (parallel spreads in a memory budget, cancel), report; `examples/export_bench`, `examples/lab_test` (lab test print package)
crates/album-jobs/       Priority worker pool, user-visible jobs with throttled progress
crates/album-layout/     Layouts (Step 7, pure Rust): template (split trees, notation), geometry (slots in mm on a preset: margins, gaps, bleed, fold), style (tokens from `assets/styles.json`), library (`assets/templates/layouts.json`, `fitting`), crop (smart crops, placement copy), score (`rank` with reasons), spread (frames a layout replaces, `arrange`, a spread as a saved layout), chapters (time order, chapters, spreads each), planner (what a spread holds, hero, runs, seeded picks), build (Auto Build: `build` → album, chapters, reports, left out), report (its options and results), title (title spread), blueprint (`assets/blueprints/*.json`), prefer (`thin_bursts`, `worth`: picks, stars, keep score), free (`free_space`: the largest empty box on a side of a page), reflow (`reflow`: an album laid out again on another preset, its cover too), cover (`new_cover`: a cover's first design); `examples/layout_sheet` (review sheet), `examples/build_bench` (Auto Build timing, neighbour repeats)
crates/album-imaging/    Format sniffing, fingerprint, EXIF/XMP read and sidecar write, preview rendering (resize, orientation, ICC→sRGB); `embed` (EXIF/XMP segments for JPEGs the app makes), `sample` (the sample project's generated photos); `analysis` (sharpness, exposure, noise, difference hash) and `judge` (issues and keep score against the shoot); `degrade` (testkit: blur, shake, exposure, noise, near copies); `examples/cull_bench` (precision, recall, speed); `testkit` makes test JPEGs; `examples/sample_shoot` writes the sample shoot and a contact sheet; `examples/make_shoot` writes a three-camera test shoot, `examples/make_bench_shoot` a 2,000 × 24 MP stand-in
crates/album-library/    Work shared by the app and MCP: import, previews, photo checks (analysis.rs: the background job; analysis_shoot.rs: issues, bursts and best shots against the shoot), marking + undo, XMP sidecar writer, missing-file check + relink (files.rs), layout suggestions and apply (layouts.rs, `layout_shape`), saved layouts (saved_layouts.rs), Auto Build photos, plan and edit (auto_build.rs), copy at another size (reflow.rs), project looks (looks.rs: import, uses, remove), MCP edit ops (design_ops.rs: syntax, OPS_HELP; design_ops_look.rs: crop, frames, text; design_ops_adjust.rs: adjust; design_ops_ornament.rs: ornament; design_words.rs: quoted words) and their edits (design.rs + design_photos.rs + design_look.rs + design_text.rs + design_ornament.rs: all or nothing, one undo step)
crates/album-render/      Spread renderer on skia-safe (export, parity goldens): backgrounds, frames, photo adjustments and looks (adjust.rs: `Grade`, LUT image; `Images::look`; `WithLooks` for project looks), one frame alone (alone.rs, for the tone check), masks and blends (mask.rs: outline, fade ramp, blend mode; parity scene `tests/support/scenes_mask.rs`), brush edges (brush.rs: brush.sksl over the frame's layer; `scenes_brush.rs`), ornaments and foils (ornament.rs, foil.rs: foil.sksl; `scenes_ornament.rs`; `examples/ornament_sheet`), the cover view's parity scene (`scenes_cover.rs`), shapes, text (text.rs), client proof pages (proof_page.rs: `render_trimmed`, then PROOF and the studio name; golden `fixtures/render/proof/page.png`), contact sheets for MCP `view` (sheet.rs; their tags: photo ids, text boxes, empty frames, soft photos in sheet_tags.rs), SSIM; mirrors packages/renderer
crates/album-proof/      Client proofs (Step 11): round.rs (proof rounds in the bundle, `spread_hash`, `proof_id`), flipbook.rs (the offline page from `assets/proof/`, data inline), feedback.rs (comments files: `import`, `set_done`), status.rs (each page approved, changes, changed, waiting or new; the album approval), share.rs (LAN share: the latest proof's page in share mode, its named images and `POST comments` behind a token; `lan_ip`, `token`), package.rs (`make`: pages from `album-render`'s `render_proof_page`, each marked changed or new since the previous round, folder and zip, part folder until done); tests/package.rs
crates/album-mcp/        MCP server for Claude Code (rmcp + axum, 127.0.0.1, bearer token, stateless): tools.rs (status, photos, mark, deliver, build, edit, view; help resources; lean schemas), albums.rs (album and range picking), deliver.rs (issues table), design.rs (build, edit), outline.rs (album outline), notes.rs (the client's answers and open comments after the outline), prompts.rs (design_album, review_album), budget_tests.rs (reply ceilings, the brief replayed), view.rs (outline or contact sheet), view_layouts.rs (`mode=layouts`), text.rs (compact tables), server.rs, config.rs (mcp.json), Host trait
packages/renderer/       CanvasKit spread renderer for the editor (same steps as album-render; text.ts, fonts.ts, adjust.ts, looks.ts, mask.ts, brush.ts, ornaments.ts, foil.ts); parity test against fixtures/render
packages/bindings/       Generated `bindings.ts` (tauri-specta), never edit by hand
assets/shaders/          SkSL shared by both renderers: textures (paper, linen, canvas, speckle), photo adjustments (adjust.sksl), brush edges (brush.sksl), metal foils (foil.sksl)
assets/proof/            The proof flipbook (flipbook.html template; flipbook.css + flipbook-notes.css; flipbook.js, its rules tested by vitest, + flipbook-page.js, the wiring; .d.ts), joined into one page by album-proof's flipbook.rs
assets/covers/           Papers for the spine (papers.json: mm a sheet)
assets/ornaments/        Ornaments of our own (ornaments.json: path data, foil colours), made by album-doc's make_ornaments example
assets/looks/            Built-in looks (.cube 17³, looks.json), made by album-doc's make_looks example
assets/blueprints/       Event blueprints for Auto Build (chapter titles and spread ranges, title fields, pacing)
assets/fonts/            Bundled OFL fonts and fonts.json (families, faces, samples, Indian-script fallbacks), read by album-doc and both renderers
fixtures/render/         Parity album, test photos, crop cases, goldens (refresh: UPDATE_GOLDENS=1 cargo test -p album-render)
brand/                   Logo, icons, splash source, generator (brand/src/generate.mjs)
docs/                    STATUS, ACTION_PLAN, steps/, architecture/, product/
```
Planned additions: `docs/architecture/system-design.md` §2.
