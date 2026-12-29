# Status
Current step: **Step 7B: creative layouts from the studio's albums** (`docs/steps/step-07b-creative-layouts.md`): all 6 albums studied ("A" to "F" of the `album-designer` skill); 257 of their spreads are in the Layouts tab as **Album designs** with their look (7B.2 done: colours from the photos, fades, curved outlines, sample words that never print). Step 11A is done (11.1–11.6). Updated 2026-12-29.

## Done
- Steps 0–6: research, plan, brand, shell; library, import, previews, marking, MCP; album documents; spread editor with parity renderers; print export (Little CMS, banded compositing, JPEG/TIFF/PNG, preflight, resume, report). Results in the step files.
- Steps 7, 9, 12 (the MVP) and 8A: layouts, Auto Build, MCP `build` / `edit` / `view` with prompts and reply ceilings; photo checks and the Cull page; re-flow. Step 10A (10.1–10.8): adjustments, looks, colour check, masks, brush edges, ornaments and foils, photo-wrap cover, soft-proof, PDF/X-4. 0.4.0 installed 2026-12-29.
- Step 11 split (owner, 2026-12-29): 11A local now, 11B (MP4 video) later. 11.1 done: client proofs (`crates/album-proof`): low-res pages marked PROOF with the studio name, an offline flipbook with comments, pins, spread and album approval and a comments file; rounds and a saved version per proof; Export page panel, palette, MCP `deliver action=proof`. 9 spreads in 3.2 s (debug); checked live in headless Edge. 11.2 done: comments files imported (app or MCP `deliver action=comments`) as numbered pins and a Comments tab in the editor, done marks, strip counts, "changed since", the open ones in MCP `view`. 11.3 done: each spread's state (approved, changes, changed, waiting, new) in the strip, the Comments tab and MCP `view`; album approval with "changed since"; then and now side by side; Export note; the next proof marks changed spreads. 11.4 done: LAN share (the latest proof on the studio's network, QR code, comments sent straight in; `qrcode` added). 11.5 done: social carousels (a spread across two 4:5 slides, the cover first, posts of at most 20 slides; Export page panel and palette). 11.6 done: contact-sheet PDFs of spreads or Library photos (A4 or A3, file names as text).

## Next
- 7B task 4: plan (plan mode) Auto Build using the album designs. Owner: which designs to take out. 0.5.0 (Step 11A) is installed; 7B is not built or pushed yet.
- Later, in a new build and version (owner, 2026-12-29): 10B (Photoshop, PSD, cutouts, upscale), 8B (AI photo selection), 11B (MP4 video). Album-grid thumbnails; larger default chapter titles (Step 9 Notes).

## Blockers / owner actions
- Builds of `album-render` need `SKIA_BINARIES_URL` (see step-05 Notes). One `target/` on D:, slim debug info.
- Owner: a real album with 0.5.0; lab test print (`Lab test print`, a PDF/X-4 too); blind review of Auto Build spreads (≥ 70 % kept); trademark check for "PixAlbum" before release.
