# Action plan

**PixAlbum** is a local-first desktop app for designing print-ready event albums. It picks the best photos with on-device AI, designs spreads from event-aware templates, exports at original quality for professional printing, and has a built-in MCP server so Claude Code can design albums with you at low token cost.

Where we are right now: [STATUS.md](STATUS.md).

**MVP (owner, 2026-12-24):** a local app for designing albums by hand, with layouts and Auto Build, and together with Claude Code over MCP. No accounts or sign-in, no code signing, auto-update or licensing, no cloud. The MVP path is **Step 7 → Step 9 → Step 12 (local release)**; Steps 8, 10 and 11 and the rest of Step 12 come after it, in an order the owner picks.

## Principles
1. **Print quality first.** Originals are never changed. Every export is rendered from the original pixels, colour-managed, and resampled only once.
2. **Local and private.** Photos, AI models and projects stay on the computer. Core work needs no account and no internet.
3. **Fast with thousands of photos.** Small preview copies (proxies), background jobs and virtual lists keep the UI smooth.
4. **AI suggests, the designer decides.** Every automatic choice shows its reason and can be undone.
5. **An original product.** We learn from SmartAlbums, Fundy Designer, Photoshop and culling tools, but never copy their names, branding, templates, UI art or text.
6. **Claude-ready and token-lean.** The app does the heavy pixel work locally; Claude Code gets short summaries and gives directions.

## Milestones
| Milestone | Steps | Result |
|---|---|---|
| M0 Plan | 0 | Research, plan, tech stack ✅ |
| M1 Foundation | 1–4 | Brand, app skeleton, photo library, album documents |
| M2 Design & Print | 5–6 | Manual editor + print-quality export → **first usable version** |
| M3 MVP | 7, 9, 12 (local) | Templates, one-click Auto Build, Claude Code designing with you over MCP, a local installer → **MVP** |
| After the MVP | 8, 10, 11, rest of 12 | On-device AI culling; covers, Photoshop round-trip; proofing; signing, auto-update, licensing, beta |

Every step ends with something you can run and tests that pass. The MCP server grows with the app: each step exposes its new abilities as MCP tools ([mcp-design.md](architecture/mcp-design.md)).

Size legend (rough, in Claude Code working sessions): S = 1–2 · M = 3–6 · L = 6–12 · XL = 12+.

---

## Step 0 — Research & plan ✅
Market research, feature spec, events and template model, tech stack, architecture, MCP design. All in `docs/`.

## Step 1 — Brand: name, logo, icon ✅ (owner logo, vector redraw; name checks still open)
Goal: a distinctive name that is safe to use, and a logo that works from 16 px up to print.
- [x] Choose the name → **PixAlbum** ([steps/step-01-brand.md](steps/step-01-brand.md))
- [ ] Check the domain, trademarks (IP India classes 9 and 42, USPTO, EUIPO), app stores, and GitHub/social handles (owner; "Pixyalbum" exists)
- [x] Logo mark + wordmark (horizontal and stacked), plus mono and reversed versions
- [x] App icon master (1024 px) and small-size variants (16–256 px)
- [x] Brand colours, UI fonts, short brand guide ([brand/brand-guide.md](../brand/brand-guide.md))

Done when: the name is confirmed and `brand/` holds SVG masters, PNG exports and the guide. Size: S.

## Step 2 — Dev environment & app skeleton ✅ (CI runs once a GitHub repo exists)
Goal: an empty but real app that builds, tests and packages on Windows (macOS in CI). Details: [steps/step-02-scaffold.md](steps/step-02-scaffold.md).
- [x] Install Microsoft C++ Build Tools, Rust (rustup, MSVC target), Node.js LTS + pnpm, Git
- [x] Monorepo: Cargo workspace (`crates/album-*`) + pnpm workspace (`apps/desktop`, `packages/*`)
- [x] Tauri 2 + React 19 + TypeScript + Vite + Tailwind v4; dark, photo-neutral theme with brand accents (shadcn/ui deferred until a component needs it)
- [x] Typed Rust⇄TS commands (tauri-specta), `tracing` logs, one error type
- [x] Biome, rustfmt, clippy, Vitest, `cargo test`; GitHub Actions on Windows + macOS
- [x] App shell: sidebar (Library · Cull · Design · Export), command palette, settings
- [x] Splash window from `brand/splash/splash.html` (driven by `window.pixSplash.set`), app icons generated from `brand/icon/app-icon-1024.png`
- [x] Fill the "Commands" and "Repo map" sections of `CLAUDE.md`; add `.claude/settings.json` (allowed commands, blocked folders); start `docs/architecture/licenses.md` library table

Done when: `pnpm tauri dev` opens the branded shell, CI is green, and `pnpm tauri build` makes an installer. Size: M.

## Step 3 — Photo library & import (M1) ✅ (benchmarked on a generated 24 MP stand-in; real shoot to follow)
Goal: import a full wedding (2,000–5,000 photos) and browse it smoothly. Details: [steps/step-03-library.md](steps/step-03-library.md) (HEIC deferred).
- [x] Project bundle + SQLite catalog (WAL mode) with schema migrations
- [x] Import folders (JPEG, TIFF, PNG, WebP, HEIC), fingerprint files, skip duplicates
- [x] Read EXIF/XMP: capture time, camera, lens, orientation, rating, label, keywords
- [x] Thumbnails: embedded preview first, then 256 px + 2048 px sRGB proxies in the background, served via a custom `pxa://` protocol
- [x] Grid (virtual, 10k+ photos), loupe, compare (2–4 up), filmstrip, sort and filter
- [x] Ratings, flags and colour labels from the keyboard; optional XMP write-back
- [x] Multi-camera time sync, missing-file relink, "select from filename list" (client favourites)
- [x] Job system: priorities, progress events, cancel, resume after restart
- [x] MCP skeleton (`status`, `photos`, `mark`) so Claude Code can inspect the app while we build

Done when: 2,000 × 24 MP JPEGs show first thumbnails in < 3 s and all proxies in < 2 min (8-core CPU), scrolling stays at 60 fps, and the project reopens instantly. Size: L.

## Step 4 — Album documents & presets (M1) ✅
Goal: a reliable album file format and print presets. Details: [steps/step-04-documents.md](steps/step-04-documents.md).
- [x] Document model in Rust (serde + specta → TS types): Album, Spread, Page, Elements; geometry in millimetres
- [x] Preset format (size, bleed, safe area, gutter, DPI, colour, file format, file naming) + ~20 built-ins (8×8 to 12×12, 11×14, A4, Indian 12×36 / 12×30 / 12×24 sheets)
- [x] "New album" wizard: event type → preset → style
- [x] Undo/redo (command log), autosave, crash-safe writes, snapshots ("versions")
- [x] Schema versioning with migration tests

Done when: you can create an album, add and reorder spreads, save, reopen and undo 100 steps, all covered by tests. Size: M.

## Step 5 — Spread editor (M2) ✅
Goal: designing by hand feels fast and precise. Details: [steps/step-05-editor.md](steps/step-05-editor.md).
- [x] CanvasKit canvas, spread strip with drag-to-reorder, zoom and pan
- [x] Guides for trim, bleed, safe area and gutter; rulers
- [x] Drag photos into frames, pan/zoom inside a frame, swap, replace, fit/fill
- [x] Snapping, smart guides, align/distribute; gap and margin sliders that reflow the layout
- [x] Backgrounds: colour, gradient, image, texture, colours picked from the photos
- [x] Text with bundled fonts (including Indic scripts), shapes, borders, corner radius, shadow, opacity
- [x] Layers panel, group/lock/hide, multi-select, copy/paste style
- [x] "Used" badges in the filmstrip; keyboard shortcuts

Done when: a 40-spread album can be designed by hand at 60 fps with 30 photos on a spread, and the parity test (editor vs export renderer) passes. Size: XL.

## Step 6 — Print-quality export (M2) ✅ (the owner's lab test print is still to come)
Goal: files any lab accepts, at the best possible quality. Details: [steps/step-06-export.md](steps/step-06-export.md).
- [x] Skia export renderer (16-bit float surface) with the same drawing rules as the editor
- [x] Colour pipeline with LittleCMS: input ICC → working space → output profile
- [x] Exactly one high-quality resample per photo (Lanczos3), straight from the original
- [x] JPEG (4:4:4, quality up to 100, ICC + DPI tags), TIFF 8/16-bit, PNG; page splitting; lab file naming; zip
- [x] Banded rendering for huge sheets, parallel export queue, export report
- [x] Preflight: effective PPI per photo, faces or text in the gutter or unsafe area, empty frames, missing files, repeated photos, page-count rules (faces come with Step 8's face detection)
- [x] Golden-image tests and a colour-target ΔE test

Done when: 40 spreads at 12×36 / 300 DPI export in < 2 min, golden tests and ΔE00 < 1 pass, and a real test print from a lab looks right. Size: L.

→ **First usable version (M2):** import, design by hand, export for print.

## Step 7 — Templates & Auto Build (MVP)
Goal: from selected photos to a full first draft in seconds. Details: [steps/step-07-templates.md](steps/step-07-templates.md).
- [x] Template model (layout × style × metadata) + seed library (~150 layouts, 6 styles to start)
- [x] Layout scoring: crop loss, faces cut, faces in the gutter, balance, variety
- [x] Suggestions panel for the current spread, shuffle, save spread as a layout (template packs after the MVP)
- [x] Auto Build core: timeline → chapters (time gaps) → spreads with pacing (airy / balanced / dense) and hero spreads
- [x] First 4 event blueprints: Kerala Hindu wedding, North Indian wedding, Christian wedding, kids' birthday; the Auto Build dialog, wizard step and title spread
- [x] MCP tools: `build`, `edit`, `view` (outline + contact sheet)
- [x] After the MVP: re-flow an album to another size (parent albums)

Done when: 400 photos become a 30-spread draft in < 5 s, no photo is placed below half the print DPI, and designers keep ≥ 70 % of spreads in a blind review. Size: XL.
Result (7.8 check): 400 photos → 30 spreads in 115 ms end to end through MCP (10 ms at most for the build itself across 288 bench runs); preflight clean, no photo below ⅔ of the DPI; no layout repeated on neighbouring spreads. The blind review is the owner's, later.

## Step 7B — Creative layouts from the studio's albums (next)
New layout patterns learned from 6 album PDFs the owner supplies. 10B, 8B and 11B come after it, in a later build and version (owner, 2026-12-29). Details: [steps/step-07b-creative-layouts.md](steps/step-07b-creative-layouts.md).

## Step 5B — Room to work (done)
Full screen, collapsible panels and a small app menu, Photoshop's hand and zoom keys. Details: [steps/step-05b-room-to-work.md](steps/step-05b-room-to-work.md).

## Step 7C — Your own fonts (done)
`.ttf` and `.otf` files the owner adds, for text in every project. Details: [steps/step-07c-custom-fonts.md](steps/step-07c-custom-fonts.md).

## Step 8 — Smart selection (after the MVP) (8A ✅, 8B to come)
Goal: find the best photos and explain why, fully offline. Split (owner, 2026-12-25) into **8A**, pure Rust without models (technical scores, duplicates and bursts, keep score, Cull page, filters, MCP, Auto Build), and **8B**, models downloaded on first use (faces, eyes, aesthetics, people). Details: `docs/steps/step-08-selection.md`.

8A:
- [x] Technical scores: sharpness, exposure, noise; difference hash (8.1, `album_imaging::analysis`)
- [x] Analysis job and catalog; duplicates and bursts with a suggested best shot (8.2)
- [x] Filters, columns, MCP fields (`analyze` folded into `photos` and `status`) (8.3)
- [x] Culling UI with buckets and reasons; "Pick the best N" (8.4)
- [x] Auto Build prefers better photos (8.5)

8B:
- [ ] Model manager: download on demand, SHA-256 check, GPU (DirectML on Windows / CoreML on macOS) with CPU fallback
- [ ] Face sharpness in the technical score
- [ ] Face detection (YuNet) for face-safe crops and the face-in-gutter / face-cut preflight warnings (moved here from Step 7 to keep the app compact; done when the test set has 0 faces cut or in the gutter)
- [ ] Faces: eyes open/closed, smile, face sharpness; emotion-aware rule (a kiss or embrace with closed eyes is not a reject)
- [ ] Survey view
- [ ] Aesthetic score + a personal taste model that learns from your picks
- [ ] Moments (zero-shot tags from blueprints); people clusters, naming, VIP coverage report
- [ ] Culling sliders; "Auto-pick N photos for the album" with faces and taste
- [ ] MCP tools: `people`, `story`

Done when: 3,000 photos are analysed in < 5 min on GPU (< 15 min on CPU), with reject precision ≥ 0.9 and recall ≥ 0.8 on our labelled test set. Size: XL.

## Step 9 — Claude Code co-pilot (MVP)
Goal: "Design a 30-spread album for this wedding, royal style, focus on family" works end to end, and Claude can also change single spreads creatively on request. Details: [steps/step-09-copilot.md](steps/step-09-copilot.md).
- [x] The tools Claude needs to design: `status`, `photos`, `mark`, `build`, `edit`, `view`, `deliver`; help resources (filter syntax, edit ops); prompts (`design_album`, `review_album`). `analyze`, `people` and `story` come with Step 8.
- [x] HTTP on localhost with a token, and a "Connect Claude Code" settings page with a copy-ready command (Step 3). Claude Code is the only client for now; no stdio mode.
- [x] Contact-sheet renderer tuned for Claude (labels, ≤ 1568 px)
- [x] Token-budget tests for every tool; live UI updates while Claude edits

Result (9.5): the brief live in Claude Code in 15 calls and 9.0k tokens of PixAlbum's share; a single-spread request in 8 calls; every change shown live, Ctrl+Z one batch at a time.

Done when: the scripted brief finishes in ≤ 15 tool calls and < 30k tokens, and you see every change live and can undo it. Size: M.

## Step 9B — A skill for Claude Code (done)
Owner (2026-12-30): one `pixalbum` skill with parts cull, design and check, holding the studio's knowledge, at few tokens. Later parts: client changes, learn an album, cover and social posts. Details: [steps/step-09b-skills.md](steps/step-09b-skills.md).

## Step 10 — Pro design tools (after the MVP)
Split (owner, 2026-12-25) into **10A**, local without models (adjustments and looks, colour check, masks and blend modes, overlays, cover and spine, soft-proof, PDF/X-4), and **10B** later (layered PSD/PSB, Edit in Photoshop, PDF/X-1a, cutouts, upscale). Details: [steps/step-10-design-tools.md](steps/step-10-design-tools.md).

- [ ] Cover and spine designer (spine width = page count × paper thickness)
- [ ] Masks, blend modes, ornament/overlay packs (gold foil, mandala, floral, film borders)
- [ ] Photo adjustments + LUT looks (.cube); colour-consistency check per spread
- [ ] Edit in Photoshop with auto-refresh; layered PSD/PSB export; PDF/X-4 and PDF/X-1a
- [ ] Background removal (cutouts), AI upscale for low-PPI photos, soft-proof with the lab's ICC profile

Size: XL.

## Step 11 — Proofing & deliverables (after the MVP)
Split (owner, 2026-12-29) into **11A**, local without new runtimes (offline flipbook proof, comments back as pins, approvals and version compare, LAN share, carousels, contact-sheet PDF), and **11B** later (MP4 video with FFmpeg). Details: [steps/step-11-proofing.md](steps/step-11-proofing.md).
- [x] Offline HTML flipbook proof with comments; import comments back as pins
- [x] LAN share with QR code, version compare, approvals
- [x] Social carousels, contact-sheet PDF
- [ ] Flip-through video (MP4) (11B)

Size: L.

## Step 12 — Release
Details: [steps/step-12-release.md](steps/step-12-release.md).
**Local release (MVP):**
- [x] Windows installer built here (`pnpm build`, unsigned), installed over the current copy with the owner's OK; app data and projects kept
- [x] A short in-app help page and a sample project; crash-safe logging checked
- [x] Performance and accessibility pass on the MVP screens; the full MVP walkthrough (import → cull → Auto Build → edit by hand and with Claude Code → export)

Done when: the owner designs and exports a real album with the installed app. Size: M.

**After the MVP:** code signing, auto-update, macOS DMG, UI languages (Hindi, Malayalam, Tamil), a beta with 5–10 photographers, licensing/activation if the app is sold.

## Later (v2+)
Cloud proofing portal and sync · direct lab ordering · template marketplace · mobile companion · plugin SDK · generative extend and object removal · IDML export · video albums.

---

## How we build it with Claude Code (low-token loop)
1. Start each task fresh (`/clear`), then say: "Read docs/STATUS.md and continue."
2. Claude reads only `STATUS.md`, the current step above, and its `steps/` file.
3. When a step starts, Claude first writes `docs/steps/step-XX-name.md` (detailed tasks and acceptance tests) from this plan, then works from that file.
4. Per task: plan mode → you approve → implement → run tests → fix.
5. At the end: update `STATUS.md` (≤ 15 lines), tick the boxes, commit.

More rules are in [CLAUDE.md](../CLAUDE.md).

## Risks
| Risk | Mitigation |
|---|---|
| Preview differs from print | The same Skia engine in editor and export; parity and golden tests |
| Colour mistakes | LittleCMS, colour-target tests, real lab test prints in Step 6 |
| Slow with big shoots | Proxies, banded export, job priorities, performance budgets checked in CI |
| AI model licences | Only commercial-safe weights; [licence register](architecture/licenses.md) |
| Scope creep | Milestone gates; MVP = Steps 1–7, 9 and a local release (12), everything else waits |
| Rust learning curve | Small crates, typed IPC, tests as feedback; Electron fallback documented in [tech-stack.md](architecture/tech-stack.md) |
| IP / trade dress | Original UI, templates and brand; no competitor assets imported |
