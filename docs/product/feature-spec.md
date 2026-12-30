# Feature spec

Priority: **P0** = MVP (M1–M3) · **P1** = v1.0 (M4–M6) · **P2** = later. ★ = differentiator vs SmartAlbums / Fundy.

## 1. Library & import
- P0 Import folders/files (JPEG, TIFF, PNG, WebP, HEIC), recursive. Originals stay where they are, referenced and never modified.
- P0 Instant thumbnails from embedded previews, then 256 px thumbnails + 2048 px proxies in the background.
- P0 Metadata: capture time, camera, lens, orientation, GPS, XMP rating/label/keywords (Lightroom, Capture One, Photo Mechanic).
- P0 Grid (10k+ photos, virtual), loupe, compare (2–4 up), filmstrip; sort/filter by time, rating, label, camera, used/unused.
- P0 Ratings, flags, colour labels, keywords from the keyboard; optional write-back to XMP sidecars.
- P0 ★ Multi-camera time sync: offset per camera body, set from one matching moment.
- P0 Missing-file detection and relink by fingerprint.
- P1 ★ Client favourites: paste a filename list / CSV from any gallery platform and select those photos.
- P1 RAW files: culling with embedded previews; RAW+JPEG pairing.
- P2 Import Lightroom Classic collections (read-only).

## 2. Smart selection (AI culling), local and offline
- P1 ★ Technical checks: sharpness (whole photo and on faces), exposure/clipping, noise.
- P1 ★ Faces: eyes closed, smile, face sharpness, looking away. Emotion-aware: closed eyes in a kiss or embrace are not rejects.
- P1 ★ Duplicates and bursts grouped, with the best shot suggested; survey view.
- P1 ★ Aesthetic score + **personal taste model** that learns from your picks and rejects (stays on your computer).
- P1 ★ A reason on every score ("2 of 3 faces blinking", "soft focus on the bride").
- P1 Strictness sliders; one click "Auto-pick N photos for the album".
- P2 Content search ("cake", "rings", "dance") using image embeddings.

## 3. Story & people
- P0 Timeline with automatic chapters from time gaps; rename/merge/split chapters.
- P1 ★ Moment tags from event blueprints (Haldi, Varmala, ring exchange, cake cutting…).
- P1 ★ People: face clusters → name them (Bride, Groom, Mother…); VIP list.
- P1 ★ Coverage report: missing key moments, under-represented VIPs, chapter balance.

## 4. Album setup & presets
- P0 Album types: page- or spread-based; flush-mount/layflat, press book, Indian sheet albums (12×36, 12×30, 12×24…), magazine.
- P0 Lab presets as data (size, bleed, safe area, gutter, DPI, colour, file format, naming); built-in generic set + user presets; import/export preset files.
- P0 Units: mm / in / cm / px; DPI shown wherever it matters.
- P1 Cover with spine (width from page count × paper thickness), wraps and flaps. Photo-wrap covers done in 10.6 (paper list or the lab's width, export at the sheet's size); flaps and dust jackets later.
- P1 ★ Re-flow an album to another size or aspect ratio (parent albums, mini books) while keeping the story.

## 5. Design editor
- P0 Spread canvas with trim/bleed/safe/gutter overlays, zoom/pan, spread strip with drag-to-reorder.
- P0 Room to work: full screen (F, F11), panels that hide (Tab or an arrow at the edge), a small app menu; hand and zoom tools with Photoshop's keys (H, Z, Space, Ctrl+Space).
- P0 Drag photos into frames; pan/zoom inside a frame; swap (drop onto another photo), replace, fit/fill.
- P0 Smart guides and snapping, align/distribute, uniform gaps and margins that reflow the layout.
- P0 Backgrounds: colour, gradient, image, texture; ★ colours suggested from the photos' palette.
- P0 Text: fonts, size, tracking, alignment; ★ Indic scripts (Devanagari, Malayalam, Tamil, Telugu, Kannada, Bengali, Gujarati) with correct shaping. Your own fonts (`.ttf`, `.otf`), added once for every project; a project keeps copies of those it uses.
- P0 Frames: border, corner radius, drop shadow, opacity; shapes and lines.
- P0 Layers panel, lock/hide, group, multi-select, copy style.
- P0 Undo/redo, autosave, version snapshots.
- P1 Masks (shape, gradient fade, brush-edge PNG), blend modes, ornament and overlay packs (gold foil, mandala, florals, film borders).
- P1 Basic photo adjustments (exposure, contrast, warmth, saturation, B&W) and LUT looks (.cube import), non-destructive.
- P1 ★ Spread consistency check: flags mismatched white balance or brightness between photos on one spread.
- P2 ★ Generative extend and object removal (local inpainting) for frames that need more canvas.

## 6. Templates & auto design
- P0 Template library by event × style ([events-and-templates.md](events-and-templates.md)); filter by photo count and orientation.
- P0 Ranked layout suggestions for the current spread's photos; shuffle through variations. Built (7B.1): Album designs, spreads of finished albums picked by hand, with their look (7B.2: colours from the photos, fades, outlines, sample words that never print); spare frames stay empty.
- P0 Auto Build: timeline + chapters → full album; pacing (airy / balanced / dense); hero spreads for top shots; album designs by event (creative for weddings and fashion, mixed with plain layouts for the rest, or simple), designs with words only when asked.
- P0 ★ Smart crop that never cuts faces; ★ keeps faces out of the gutter; respects subject position.
- P0 Save any spread as a template; template packs (import/export).
- P1 ★ Procedural layout generator ("infinite layouts") with scoring (crop loss, balance, variety).
- P1 ★ Event blueprints drive chapter order, must-have moments and title pages.
- P1 ★ Claude creates new templates from a text brief (via MCP).

## 7. Export & print (quality core)
- P0 Render from originals: colour-managed (ICC), one high-quality resample, 8- or 16-bit pipeline.
- P0 JPEG (quality up to 100, 4:4:4, embedded ICC + DPI), TIFF (8/16-bit, LZW/ZIP), PNG.
- P0 Spread or page-split output, lab file naming, zip package.
- P0 Preflight: effective PPI per photo, faces/text in the gutter or unsafe area, empty frames, missing files, a photo used twice, page-count rules.
- P0 Export queue: parallel, cancellable, resumable; export report.
- P1 PDF/X-4 (RGB) and PDF/X-1a (CMYK via ICC) with trim and bleed boxes. PDF/X-4 done (Step 10.8): one PDF for the album and one for the cover, each page the spread as one JPEG at the export DPI and profile, the output intent from the export profile.
- P1 Layered PSD/PSB (photo layers with masks) for finishing in Photoshop.
- P1 Proof exports: low-res with watermark; contact-sheet PDF. Built (11.6): the album's spreads (Export page) or photos of the Library (the selection or everything listed) on A4 or A3, three picture sizes, file names as text a client can copy, an optional PROOF mark.
- P1 ★ Soft-proof with the lab's ICC profile.
- P1 ★ Resolution rescue: local AI upscale for photos below the target PPI.
- P2 IDML export.

## 8. Proofing & deliverables
- P1 ★ Offline HTML flipbook (one folder or zip, works without our servers) with client comments; import comments back as pins. Built (11.1): proofs from the Export page, the palette or MCP `deliver action=proof`; low-res pages marked PROOF and the studio name; per-spread and album approval; comments saved as a file to send back. Built (11.2): the file imported from the Export page, the editor or MCP `deliver action=comments` as numbered pins on the spreads and a Comments tab (done marks, Next, "changed since proof N"), counts in the spread strip, open comments in MCP `view`. Built (11.3): approvals tracked per spread and for the album (see section below).
- P1 ★ LAN share with QR code for in-studio review on phones and tablets. Built (11.4): the album's latest proof served on the studio's network at a link with a random token, shown as a QR code on the Export page; the client presses Send to the studio and the comments and verdicts come straight into the album; stops with the project and the app.
- P1 Version compare and approval tracking. Built (11.3): each spread approved, needs changes, changed since the proof, waiting or new (strip marks, the Comments tab, MCP `view`), the album's approval and whether it changed since, a spread then and now side by side (button and palette), an Export page note on spreads not approved, and the next proof marks changed and new spreads for the client.
- P1 Flip-through video (MP4), social carousels (4:5) from spreads. Carousels built (11.5): each spread across two 1080 × 1350 slides that swipe as one picture, the front cover first, white, warm or charcoal bands, the studio name on the last slide, cut into posts of at most 20 slides; from the Export page or the palette.
- P2 Cloud proofing portal, direct lab ordering.

## 9. Integrations
- P1 Edit in Photoshop (or any editor) → auto-refresh when the file changes.
- P1 XMP read/write for Lightroom, Capture One, Photo Mechanic.
- P2 Lightroom Classic plugin (send a collection to an album).

## 10. Claude Code (MCP), see [mcp-design.md](../architecture/mcp-design.md)
- P0 MCP skeleton from Step 3 (status, photo queries) for development.
- P1 ★ Full tool set: import, analyze, query, mark, people, story, build, edit, view (contact sheet), deliver.
- P1 ★ Prompts: design an album from a brief, review an album, cull a shoot.
- P1 ★ A `pixalbum` skill with the studio's knowledge: cull, design, check. Built (Step 9B): the app shortlists and checks for free, Claude judges the photos and leaves; copied to Claude Code with `pnpm skill:sync`. Later: client changes, learn an album from a PDF, cover and social posts.

## 11. Platform
- P0 Windows 10/11 x64 first; macOS (Apple Silicon) next; Linux best-effort.
- P0 Project bundles, autosave, crash-safe writes, snapshots.
- P0 Dark UI by default with photo-neutral greys; light theme option; shortcuts + command palette.
- P1 GPU acceleration for AI (DirectML / CoreML) with CPU fallback.
- P1 UI languages: English first; Hindi, Malayalam, Tamil later.
- P1 Installer, auto-update, code signing; licensing/activation if sold.
