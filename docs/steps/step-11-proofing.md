# Step 11 — Proofing and deliverables

Goal: a studio shows the album to its client and gets their comments and approval back without any server of ours, then hands over small deliverables. Split in two (owner, 2026-12-29), as Steps 8 and 10 were:
- **11A, now:** local, no new runtime. An offline flipbook proof, client comments back as pins, approvals and version compare, LAN share with a QR code, 4:5 social carousels, a contact-sheet PDF.
- **11B, later:** the MP4 flip-through video (FFmpeg as a separate program, downloaded on first use).

Done when (11A):
- a proof is one folder (or zip) that opens in any browser with no network, shows every spread, and lets the client comment, pin, approve spreads and approve the album;
- the client's comments come back into the album as pins on the right spreads, by a file or live over LAN share;
- the studio sees which spreads are approved, which need changes, and which changed since the proof the client saw;
- carousels and a contact-sheet PDF come out of the same album.

Size: L (11A: M–L).

## Decisions (owner, 2026-12-29)
- **Comments come back both ways.** The offline flipbook keeps the client's comments in their browser and saves them to a small comments file they send back (email, WhatsApp); the studio imports it. Over LAN share in the studio, comments go straight into the app.
- **Proof images are low resolution with a light diagonal "PROOF"** (and the studio name, when one is set in Settings), about 1600 px wide, sRGB, drawn by the export renderer from the preview cache, never from the originals.
- **Approval per spread and for the album.** The client marks each spread Approved or Needs changes, then approves the whole album. The studio sees what is open and what changed since the version the client saw.

## Design
- **A proof is a round.** Making one saves an album version ("Proof 1, sent …"), records each spread's content hash, and writes `<album> proof N/` (`index.html`, `spreads/NN.jpg`) and its zip into the album's export folder. The proof's facts live in the project bundle (`proofs/<album id>.json`), outside undo, like export settings.
- **The flipbook is one HTML file of our own** (plain HTML, CSS and JS, no framework, no network, no third-party template): the proof's data is inline, since browsers block reading files beside a page opened from disk. Spread by spread with a strip of thumbnails; a comment on a spread or pinned to a point of it; Approved / Needs changes; Approve the album; the client's name; "Save comments" downloads `<album> comments N.json`.
- **Comments in the app** are pins on the spread (the editor's overlay) and a list per spread that can be marked done. Pins are kept by spread id and as fractions of the spread, so they stay where the client put them if the spread was not changed.
- **LAN share** serves the latest proof from the app on the studio's network (axum, already used for MCP) at a URL with a random token, shown as a QR code; it takes comments and verdicts and nothing else; off until turned on and stops with the app. Windows asks once to allow the network.
- **MCP stays at seven tools:** comments and approvals show in `view`'s outline; `deliver` gains `action=proof`.

## Increments (each ends green)
1. **The proof package:** proof images (watermark, Settings "Studio name"), the flipbook page, proof records with a saved version, "Make a proof" (album view, palette, MCP `deliver action=proof`), the folder and zip.
2. **Comments back as pins:** import a comments file (checked against its proof), feedback rounds in the bundle, pins on the canvas and a comments list in the editor, done marks, counts in the strip and in MCP's outline.
3. **Approvals and version compare:** each spread's status (approved, needs changes, changed since the proof), the album's approval, a spread then and now side by side, an Export page note for spreads not approved, the next proof marks changed spreads for the client.
4. **LAN share:** the server, the QR code (new dependency, licence check), comments and verdicts live into the app.
5. **Social carousels:** 4:5 images (1080 × 1350) from spreads.
6. **Contact-sheet PDF:** the album's spreads (or chosen photos) on printable pages.

## Tasks
- [x] 0 Docs: this file and the ACTION_PLAN link
- [x] 1 The proof package: `crates/album-proof` (rounds in `proofs/<album id>.json` with page hashes and the saved version "Proof N"; the flipbook page from `assets/proof/flipbook.{html,css,js}`, data inline, a CSP with no network; the package written in a hidden part folder, then the zip), `album-render` proof pages (trimmed, 1600 px, diagonal PROOF, studio name in the corner; golden `fixtures/render/proof/page.png`), Settings "Studio name", the Export page's Client proof panel, palette "Make a client proof" / "Show the latest client proof", MCP `deliver action=proof` (tool definitions 1,147 / 1,150 tokens). Comments file: `pixalbumComments: 1`, proof id, client, album verdict, each page's verdict and comments with pins as fractions. Checked live on the sample (9 spreads): 3.2 s in a debug build, page 26 KB, zip 0.88 MB; in headless Edge from disk: verdicts, a pinned comment, approve the album, Save comments refused without a name then downloaded, a reload keeps it all; phone width fixed (the spread rode over the header).
- [x] 2 Comments back as pins: `album-proof` `feedback.rs` imports a comments file into the album's proof book (`feedback` beside `rounds`; checked against the album and a proof on record; at most 8 MB, 500 comments, 4,000 characters each; pins clamped; a later save from the same client replaces the earlier one and keeps done marks; the same file again is refused). The app lists each comment on the spread it is on now (the cover's too; 0 when the spread is gone), the photo under its pin (front-most visible frame, rotation counted, as the editor's hit test) and whether the spread changed since that proof. Editor: a Comments tab (open first, Done / Open again, "N done", "Changed since proof N", N open on other spreads and Next, Import comments…), numbered pins over the canvas while the tab shows (a pin picks its comment and the frame under it), a gold count on strip thumbnails. Export page: Import comments…, each file's line, the album approval. Palette: Import client comments, Next client comment, Show client comments. MCP `deliver action=comments dest=<file>` and `view`'s outline ending with the open comments (tool definitions 1,148 / 1,150; `CommentsImportedEvent` reloads the UI). Checked live on the sample: proof 1, a comments file from headless Edge, imported by MCP (`s3 p0008: Make this photo brighter, please`), the pin on that frame, Done (badge 2 → 1), a Claude layout change shows "Changed since proof 1" in the panel and in `view`, Next from spread 1, the Export page lines, re-import refused.
- [x] 3 Approvals and version compare: `album-proof` `status.rs` gives each page's state against the proof book (approved, needs changes, changed since the proof, waiting, new; an answer counts only while the page's hash still matches the round it answered) and the album's approval with "changed since" (a page differs or the page count changed). The next proof marks each page `since: changed|new` against the previous round; the flipbook shows "Changed since proof N" beside the spread's name, a dashed border on its thumbnail and "N pages changed since proof N" in the header. Then and now: `album-render` `render_trimmed` (the proof page without its marks), `AlbumStore::version_album`, the app's `proof_compare` (the proof's saved version and the album now, from previews, served at `pxa://…/compare/<token>`). Editor: a state mark before each strip number (gold check, ember dot, mist ring), the Comments tab's state line, "Compare with proof N" (the dialog side by side) and the album line; palette "Compare spread with the proof". Export page: "Not approved by the client: …" under the check, and the album line says when it changed since. MCP `view`'s outline: `client proof N: album approved on proof 1 (changed since); approved s2; changes s3; changed s4; waiting …; new …` before the open comments (its own reply ceiling, 592 / 650 tokens; tool definitions unchanged). Checked live on the sample: proof 1, the Edge client file (spread 2 approved, spread 3 changes, album approved) imported by MCP, the strip marks and panel lines, a Claude layout change on spread 2 (ring, "Changed since proof 1", album "it changed since", the `view` line), compare on spread 2 (the old layout beside the new) and by the palette on spread 3, the Export note, proof 2 with `previous: 1` and spread 2 marked in Edge. Fixed on the way: the flipbook's `.since` pill rule also hit the marked thumbnail and pushed the strip apart (now `p.since`).
- [ ] 4 LAN share
- [ ] 5 Social carousels
- [ ] 6 Contact-sheet PDF

## Notes
- Proofs draw from the preview cache only. A photo without a preview fails the job with "make the proof again in a minute" while PixAlbum makes it.
- `assets/proof/flipbook.js` (441 lines) and `flipbook.css` (496) are over the ~400 rule: split them when 11.4 touches them (more inline placeholders in the template).
- `assets/proof/flipbook.html` is left out of biome: it is a template with placeholders, not HTML until filled.
