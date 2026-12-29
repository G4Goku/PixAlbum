# Status
Current step: **Step 11A: proofing and deliverables** (`docs/steps/step-11-proofing.md`): done, 11.1–11.6. The next step is the owner's choice. Updated 2026-12-29.

## Done
- Steps 0–6: research, plan, brand, shell; library, import, previews, marking, MCP; album documents; spread editor with parity renderers; print export (Little CMS, banded compositing, JPEG/TIFF/PNG, preflight, resume, report). Results in the step files.
- Steps 7, 9, 12 (the MVP) and 8A: layouts, Auto Build, MCP `build` / `edit` / `view` with prompts and reply ceilings; photo checks and the Cull page; re-flow. Step 10A (10.1–10.8): adjustments, looks, colour check, masks, brush edges, ornaments and foils, photo-wrap cover, soft-proof, PDF/X-4. 0.4.0 installed 2026-12-29.
- Step 11 split (owner, 2026-12-29): 11A local now, 11B (MP4 video) later. 11.1 done: client proofs (`crates/album-proof`): low-res pages marked PROOF with the studio name, an offline flipbook with comments, pins, spread and album approval and a comments file; rounds and a saved version per proof; Export page panel, palette, MCP `deliver action=proof`. 9 spreads in 3.2 s (debug); checked live in headless Edge. 11.2 done: comments files imported (app or MCP `deliver action=comments`) as numbered pins and a Comments tab in the editor, done marks, strip counts, "changed since", the open ones in MCP `view`. 11.3 done: each spread's state (approved, changes, changed, waiting, new) in the strip, the Comments tab and MCP `view`; album approval with "changed since"; then and now side by side; Export note; the next proof marks changed spreads. 11.4 done: LAN share (the latest proof on the studio's network, QR code, comments sent straight in; `qrcode` added). 11.5 done: social carousels (a spread across two 4:5 slides, the cover first, posts of at most 20 slides; Export page panel and palette). 11.6 done: contact-sheet PDFs of spreads or Library photos (A4 or A3, file names as text).

## Next
- Release 0.5.0 with Step 11A for the installed app (owner's OK first), then pick the next step.
- Later: 10B, 8B (ask the owner first), 11B. Album-grid thumbnails; larger default chapter titles (Step 9 Notes).

## Blockers / owner actions
- Builds of `album-render` need `SKIA_BINARIES_URL` (see step-05 Notes). One `target/` on D:, slim debug info.
- Owner: a real album with 0.4.0; lab test print (`Lab test print`, a PDF/X-4 too); blind review of Auto Build spreads (≥ 70 % kept); trademark check for "PixAlbum" before release.
