# Step 7B — Creative layouts from the studio's albums

Goal: richer spreads for Auto Build and the Layouts tab, learned from 6 finished album PDFs the owner supplies one at a time.

## Decisions (owner, 2026-12-29)
- This comes next. 10B, 8B and 11B wait for a later build and version (see STATUS).
- The owner uploads the PDFs one by one.

## Rules
- Take the design ideas: photo positions, sizes, gaps, bleeds, layering, pacing, where text sits, colour and frame styles. Draw every ornament, texture and background ourselves; do not lift artwork, fonts or logos from the PDFs (CLAUDE.md: no third-party templates).
- The PDFs and the people in them stay out of the repository, fixtures and commits. Notes name an album by number only.

## What the app has now
- 179 layouts in `assets/templates/layouts.json`: split trees (rows and columns, a hero, bleeds, empty space).
- Free-form layouts (`free` in `LayoutSpec`: rectangles as 0–1 of the spread; "Save as layout" writes them): any position, overlaps included. They keep positions only: not opacity, black and white, fades, borders, rotation or text.
- A split tree cannot say: photos that overlap, a photo behind the others, pinwheels and stepped tiles, tilted photos, shapes and fades per slot, a place for text. The editor can already draw most of these by hand (Step 10A).
- Earlier notes on the owner's reference albums, in the `album-designer` skill (`references/layouts.md`, `patterns.md`, `style-guide.md`): compare with each PDF.

## Album 1 (24×16 in, 58 spreads and two covers; studied 2026-12-29)
Same album as "album A" in the `album-designer` skill: `layouts/studio-a.json` has every spread with photo positions in percent. Outlines drawn over all 58 pages: they match, except where the notes changed a page on purpose (photos that crossed the fold, or lay on another sharp photo, were moved). Those were measured again from the PDF, so the app has the original positions.

What the app needs for them (counted by script from the recorded layouts):

| Album | Spreads | Plain rows and columns | Rows and columns, plus pale or b/w tile, colour, text, fade | Photos on a photo |
|---|---|---|---|---|
| A | 58 | 23 | 15 | 20 |
| B–F (from the notes, PDFs not checked yet) | 206 | 110 | 73 | 23 |

Patterns, new to the app unless marked:
- **Layered:** a pale photo behind smaller ones, on one page or over the fold; a wide sharp photo with a framed one on it; a photo that melts into the paper with the next one on its fading part; a small pair on a pale photo inside a block.
- **Tiles with a role:** pale tile, black and white tile, colour or motif tile, tile with a word. Tiny b/w candids beside large photos.
- **Broken edges:** one tile rises off the top, one sinks off the foot, steps with white notches, a block that hangs from the top (the notation can say most of these; the 179 layouts rarely do).
- **Both pages as one:** a band or roof of photos over both pages, a shared foot line, a shared middle joint, a joint past the fold.
- **Pinwheel** round a small motif tile.
- **Quilt:** rows whose joints never line up, 8 to 16 photos (the app has a few).
- **Quiet spreads:** full page beside one small photo in deep white, uneven margins.
- **Text places:** script title and small lines on the empty part of a photo, in a missing tile, or in the white line between rows.
- **Finish:** white hairlines between photos, thin white edge round a photo on a photo, one pale circle or soft colour wash behind a corner. Paper stays white.
- **Pace:** a couple or single portrait after every two or three dense family spreads.

## Album designs (7B.1, 2026-12-29)
- `assets/templates/album_designs.json`: 58 free-form layouts of 2 to 18 photos, back photo first, 28 of them across the fold. Photos off the page are written past the edge and cut to the preset's bleed.
- `Library::album_designs()` is apart from `Library::builtin()`, so suggestions, Auto Build and re-flow do not use them. Claude's `layout sN <id>` takes a design's id.
- Layouts tab, **Album designs**: every design with room for the spread's photos, closest count first (all 58 on an empty spread). Spare frames stay empty; too-small designs are not offered. Press books get none across the fold; single pages get none.
- Checked live on the sample (12 × 12 in): 58 on an empty spread, click and undo, 4 photos on a design that overlaps and crosses the fold, 6 photos in 8 frames, both exported and matching the canvas.
- Not kept yet: pale photos, black and white, fades, thin borders, text places. The 20 layered designs need the back photo's Opacity set by hand.
- The positions suit 24 × 16 in best; wider books stretch them.
- An empty frame still exports its style's border and shadow (as before); the Export page warns about it.

## Tasks
- [ ] 1 (1 of 6 done) For each PDF: go through every spread, list its patterns (new, or one the app has), and show the owner the list
- [x] 1.1 Album 1's 58 spreads in the Layouts tab, photo positions only (see "Album designs")
- [ ] 2 After the PDFs: plan the layout format for what split trees cannot say (plan mode)
- [ ] 3 Add the layouts, review sheet (`examples/layout_sheet`), owner's pick
- [ ] 4 Auto Build uses them with variety; styles, backgrounds and ornaments to match
