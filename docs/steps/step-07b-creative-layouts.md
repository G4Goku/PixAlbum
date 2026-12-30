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

## Album 2 (30×12 in, 46 spreads and two covers; studied 2026-12-29)
"Album B" in the skill (`layouts/studio-b.json`). Outlines drawn over all 46 pages: they match, except spread 42 (the second giant photo starts left of the fold) and the left column of spread 44; both measured again. Spread 43's joints are up to 1 % off in the original; the app keeps clean quarters.

45 designs added (3 to 25 photos, 5 across the fold). Spread 26 is left out: the same places as spread 21. New against album 1:
- **Touching photos** in colour and black and white with no gap between them, from edge to edge.
- **Slits:** narrow tall photos hung at different heights; a photo half on a colour field.
- **Detail strip:** one thin black and white detail between two rows, over one or both pages, with a line of words on it.
- **Scene over both pages** with one or two framed photos on it; a slim detail photo at the joint.
- **Film rows:** four tall frames of one moment; eight frames of one ritual.
- **Clusters:** small groups of guests, food and venue photos with white between the groups; up to 25 photos on a spread.
- **Paper:** very pale lilac or blue pages, one dark page beside a white one.

## Album 3 (30×12 in, 60 spreads and two covers; studied 2026-12-29)
"Album C" in the skill (`layouts/studio-c.json`). Outlines drawn over all 60 pages: they match, except three measured again: 26 and 40 (the large photo runs over the fold) and 37 (the framed photo lies on the large one).

58 designs added (2 to 18 photos, 5 across the fold). Left out as repeats within 2 % of a place: 43 (as album 1's 44) and 48 (as album 2's 43). New against albums 1 and 2:
- **Triptych:** a tall black and white photo between two lower ones, touching, on a dark page.
- **Three bands** on one page without gaps: detail, black and white portrait, detail; or one large photo with a black and white strip laid across it.
- **Off the fold:** a large photo that runs a few percent over the fold beside a smaller one or a column.
- **Half a field:** a photo or pair that lies half on a colour block and half on white.
- **Tinted columns:** tall beige or grey strips between photos; one tile of a grid as plain colour.
- **Ring:** eight photos round one smaller photo set in white.
- **Fringe:** columns of different heights that hang and stand (4, 4, 2, 2, 1).
- **Frosted band:** a pale see-through band over a photo's foot that carries the words; words set on their side in a narrow gap.
- **Framed block:** a white edge round a whole group of photos on a brown or sand page; rounded corners on one family spread.

## Album 4 (30×12 in, 22 spreads and two covers; studied 2026-12-29)
"Album D" in the skill (`layouts/studio-d.json`): a couple album with few photos a spread and many effects. Outlines drawn over all 22 pages: they match. Changed for positions without the effects:
- 11 and 12: one photo shown half black and white, half colour, was recorded as two frames on top of each other; one frame now.
- 13, 16 and 21: photos that melt or meet on a circle touch where the join shows, so none hides another.

19 designs added (2 to 8 photos, 3 across the fold). Left out as repeats within 2 % of a place: 2 and 3 (as album 2's 43) and 5 (as album 1's 44). New against albums 1 to 3, almost all in the look (the step after the PDFs goes back to every spread, the left-out ones too):
- **One photo in two tones:** a slice, or all above a sweeping white curve, in black and white, the rest in colour.
- **Lens:** a great circle in a fine line over both pages, one place in four moments; a large photo with one round edge; a soft half circle behind a pair.
- **Leaf corners:** two or three large round corners on a frame or on a touching pair; small rounded frames.
- **Melt:** two photos of one place run into each other; a giant black and white portrait melts in from the edge.
- **Detail as ground:** hands or garland fill the page under a rounded whole photo.
- **Keyline:** one thin rounded line round the whole spread.
- **Cards on the foot:** three small rounded frames half on a hanging photo, half on white.
- **Mirror cut:** photos cut along the edge of the mirror in the picture.
- **Haze** along the foot of a full photo, with script on it; a dark bar with words on their side; strips of hands under the portraits.

## Album 5 (32×12 in, 50 spreads and two covers; studied 2026-12-29)
"Album E" in the skill (`layouts/studio-e.json`). Outlines drawn over all 50 pages. The notes had moved photos off the fold on ten spreads (4, 12, 15, 19, 34, 36–40); measured again from the PDF, so the app has the original places.

50 designs added (2 to 19 photos, 14 across the fold); none repeats an earlier one. New against albums 1 to 4:
- **One row over both pages:** three to five photos of different widths on one top and foot line, joints anywhere but the fold; full photo, then a lower row.
- **Pair past the fold:** a small photo in deep white, then two full-height photos that start left of the fold.
- **Interlock:** one tile near the fold rises above its row and lies on its neighbours.
- **Row on a photo:** three frames in a line, the first lying on the edge of a full photo.
- **Contact wall:** 16 to 19 equal family photos in three rows over both pages.
- **Candid towers:** eight tiny photos in two columns, then two, one large, one tall.
- **Pale tiles with one word**, and a pale photo under rows of frames.
- **Panels:** a tall colour panel (rounded on one corner) with a line drawing and a long text; a detail between two grey blocks; a photo half on beige with a white mat.
- **Text columns:** a narrow column of centred text beside a full photo; a big word across a photo's foot.

## Album 6 (24×15 in, five spreads 24×16; 28 spreads and two covers; studied 2026-12-29)
"Album F" in the skill (`layouts/studio-f.json`): a couple album, mostly two or three photos a spread. Outlines drawn over all 28 pages; measured again: 5, 8, 12, 15, 17, 21, 24 (four small frames lie on the large photo of 12; photos that melt or share one wall touch at the join).

22 designs added (2 to 9 photos, 4 across the fold). Left out as repeats within 2 % of a place: 6 and 22 (as album 5's 27), 11 (album 1's 52), 15 (3), 25 (7), 27 (9). New against albums 1 to 5, mostly in the look:
- **Colour pages** taken from the clothes or the place (deep red, rust, blue, brown): a framed photo on one, or a thin edge of it round a full page.
- **Nine tiles with a colour heart:** colour and black and white mixed, a short text in the middle tile.
- **Keyline:** a thin rounded line just inside a full photo; loose line corners round a framed one; a line box behind a frame.
- **Slice:** a tall narrow photo with two round corners beside the full page, names set on their side.
- **Frame on a pale portrait:** a white-edged photo half on white, half on a pale close-up.
- **Haze:** the foot of a full photo melts into paper or into its own colour, with text on it; two photos melt into one sky.
- **One wall:** two photos of one background join without a line; a slim black and white one in a thin red edge beside them.
- **Slim colour bar** at the outer edge.

## Album designs (7B.1, 2026-12-29)
- `assets/templates/album_designs.json`: 252 free-form layouts of 2 to 25 photos (58 of album 1, 45 of album 2, 58 of album 3, 19 of album 4, 50 of album 5, 22 of album 6; ids start with the album's letter), back photo first, 59 of them across the fold. Photos off the page are written past the edge and cut to the preset's bleed.
- `Library::album_designs()` is apart from `Library::builtin()`, so suggestions and re-flow do not use them (Auto Build does since 7B.4). Claude's `layout sN <id>` takes a design's id.
- Layouts tab, **Album designs**: every design with room for the spread's photos, closest count first (all on an empty spread, those from an album of the same shape first: `SHAPES` in `album_designs.rs`, one line per album). Spare frames stay empty; too-small designs are not offered. Press books get none across the fold; single pages get none.
- A thin strip (over 4:1) is never the main photo's place. One layout holds up to 30 photos (`MAX_SLOTS`, was 24).
- Checked live with album 1 on the sample (12 × 12 in): 58 on an empty spread, click and undo, 4 photos on a design that overlaps and crosses the fold, 6 photos in 8 frames, both exported and matching the canvas.
- The positions suit a book of the album's own shape best (1: 3:2, 2 to 4: 5:2, 5: 8:3, 6: 8:5); other shapes stretch them.
- An empty frame still exports its style's border and shadow (as before); the Export page warns about it.

## The look of the designs (7B.2, 2026-12-29)
Owner's choices: colours come from the photos on the spread (an empty spread: the album style's); sample words show in the editor and are never printed.
- **257 designs** (five came back for their look: 3's 48, 4's 5, 6's 11, 15 and 22); 154 have a look, 65 have places for words. Still left out, the same as another in place and look: 2's 26, 3's 43, 4's 2 and 3, 6's 6, 25 and 27.
- **Format:** a slot's `look` (opacity, mono, edge, radius, corners, fade, shape), a design's `page` colour and `decor` (block, outline, words; `over` = photos under it). Colours are roles (paper, soft, accent, deep, ink, black, white), lengths are shares of the spread's height (`album-layout/src/look.rs`).
- **Placing** (`dress.rs`, `arrange`): one undo step. The next design or layout takes away what the last one placed, its page colour, edges and black and white; the user's own text and shapes, typed-over words and locked elements stay. Words turn to ink, white or near black where their colour would not read (contrast 3).
- A photo's own exposure and colour changes now follow it into any new layout (they were dropped before). A copy at another size does not keep a design's look.
- **Sample words:** `TextBox.sample`; `album-render` skips them, so no export, PDF, proof, carousel or contact sheet has them. Typing clears the mark.
- **New effects in both renderers,** golden and parity scene 20: shapes fade; fades on both sides or both ends; a radius for each corner; round-left, round-right, lens and wave outlines (drawn by us, also with a brush edge). Arrange tab: Fade for shapes, "Each corner on its own", four more shapes. Claude: `frames s3 radius 8 0 8 0 shape lens fade sides 40`, `layout s3 <id> plain`.
- Where an album showed one photo twice in two tones (4's 11 and 12), the app uses two photos, or a dark strip over one.
- Every design was drawn and compared with its page (corrections in the generator, outside the repo). Live on the sample (debug build): list open 0.25 s, one design 0.17 to 0.3 s, the list call 20 ms; undo gives the same spread back; the exported file matches the canvas.

## Auto Build with the designs (7B.4, 2026-12-30)
Owner's choices: it adapts to the event (weddings and fashion creative, other functions normal and creative mixed); words only when the owner asks.
- **Designs:** Auto (by `creative` in `assets/events.json`; new event Fashion shoot), Creative (a design wherever one suits), Mixed (turns with plain layouts), Simple (plain only, the album as it was before: tested by digest). In the Auto Build form, the New album wizard and MCP `build designs=…`. The sample album stays Simple.
- **Words:** off in every new form; then the 65 designs with places for words are left out. MCP `words=true`, only if the user asks. The title spread keeps its own switch.
- **A design suits a group** (`album-layout/src/designs.rs`) when it has exactly as many places as photos, scores 60 or more, prints every photo at 65 % of the DPI or more (with small photos: nearly as sharp as the plain layout would, never below half), and cuts no photo by more than 70 %. Of those, the least used in the album, then the seed's pick within 10 points of the best (6 points for a look, up to 20 off for a book of another shape). None: a plain layout. The opening photo of a chapter is always plain.
- **Group sizes** lean to sizes whose designs are not used up yet, so 250 photos on 30 spreads give 23 different designs on 24 spreads. No more photos a spread than the style's plain layouts hold, so bigger designs stay for use by hand. At the most photos a spread can hold, sizes cannot vary and designs repeat sooner.
- **Colours:** one palette a chapter, from its photos (`Colors`, given by `album-library`); a preview reads no thumbnails and has the same spreads.
- **Look at whole albums:** `cargo run -p album-library --release --example build_sheet -- <folder> [preset] [style] [simple|half|creative] [photos] [seed] [words]`. Timing and repeats: `build_bench` (400 photos under 0.1 s).
- Checked live in a test copy with the sample: the form and wizard, preview against built album, words on and off, undo, one spread exported, MCP `build`. The sample's small photos get fewer designs (6 of 12 spreads); from 24 MP photos nearly every spread is one.
- Limits: no face detection yet, so on lay-flat books and sheets a design may put a face on the fold; a chapter's opening photo stays plain.

## Tasks
- [x] 1 For each PDF: go through every spread, list its patterns (new, or one the app has), and show the owner the list
- [x] 1.1 Album 1's 58 spreads in the Layouts tab, photo positions only (see "Album designs")
- [x] 1.2 Album 2's spreads (45 designs)
- [x] 1.3 Album 3's spreads (58 designs)
- [x] 1.4 Album 4's spreads (19 designs)
- [x] 1.5 Album 5's spreads (50 designs)
- [x] 1.6 Album 6's spreads (22 designs)
- [x] 2 After the PDFs: plan the layout format for what split trees cannot say (plan mode)
- [x] 3 Add the look to the designs, review sheet (`cargo run -p album-library --example design_sheet -- <folder> [id prefix]`)
- [x] 3.1 Owner's pick (2026-12-29): all 257 designs stay
- [x] 4 Auto Build uses them with variety, colours to match by chapter (see "Auto Build with the designs"); ornaments are not added by Auto Build
