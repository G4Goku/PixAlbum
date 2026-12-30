# Design: from the picks to the album

**Need**, asked in one message if missing: album name, function, open size (30x12 is `sheet-12x30`, 36x12 `sheet-12x36`; a wrong preset lists the right ones), number of leaves. Read the event file.

**Aim:** about 15 calls, 2 overviews and 4 sheets for 15 leaves. The ops you need are here; do not ask for `help`.

## 1. Build
`build new="…" preset=… style=… event=… spreads=<leaves> title="" photos=picks`. Styles: editorial for the studio's white look, minimal-classic for a quiet warm white. The dark or coloured ones (royal-heritage, modern-bold, kids-playful) only when the user asks. `designs` stays auto. `words=true` and a title only if the user asked.

The outline must show exactly the leaves ordered. Many photos left out: say so, or offer more leaves. Fewer than 3 a leaf: say so.

## 2. See the whole
`view mode=overview` once. Judge the run, not single leaves:
- After two busy leaves (7 photos or more) comes a quiet one (1 to 3).
- Neighbours differ in shape. The peak of the day has the largest photo.
- Couple leaves rest between family leaves, never a long run of mosaics.
- Same light on a leaf: night beside daylight looks like an accident.

Score each leaf 1 to 5 for: a clear hero, feeling, air, light and colour together, surprise. Under 4 in any is weak.

## 3. Look at the weak ones
`view mode=check` names leaves with a photo over the fold, a hard crop, a repeat. Leaves whose photos or design you will change anyway need no closer look now. Only for a doubt the overview cannot settle: one `view mode=sheet spreads=…`, 3 or 4 leaves.

## 4. Improve
Fix the photos first, the layout second.
1. **Photos.** `photos s7 p12 p40 p41` sets what a leaf holds, taking them from other leaves too. Use it to give the peak fewer photos and a family leaf more, to pair a wide with a close one, and a face with hands. Vary the count from leaf to leaf: each count has its own designs. People look into the leaf, towards the fold.
2. **Design.** Read `patterns.md` once. Ask what the photos do, not how many they are: a gesture, a sequence, posed then laughing. After the photos are set, `view spreads=2,5,7 mode=designs` lists three for each weak leaf in one call; `view spreads=7 mode="designs rise"` asks for one idea. A score under 75 usually means hard crops: change what the leaf holds, or take another. Then `layout s7 <id>`. Not the same main pattern on two leaves in a row.
3. **The big frame.** `swap p12 p40` puts the right photo in it and keeps the design. `hero` and `photos` lay the leaf out plain: use them before `layout`, never after.
4. **Crops.** `crop p12 1 0.5 0.3` moves the view to keep heads, hands and feet of a posed family. A tall photo in a flat frame shows a third of itself, a wide one in a narrow frame too: `swap` the two. If a person is on the fold: move the crop, swap in a photo with a calm middle, or take another design.

Send photo changes for all weak leaves in one `edit`, then the designs, swaps and crops in one more. Look once at the changed leaves, up to 4 a sheet, and repair in one last `edit`. End with one overview, not with every leaf again.

Leave good leaves alone. No ornaments, frames, textures or words nobody asked for.

## 5. Stop
`deliver` once for print problems. Then tell the user in a few lines: leaves per event, the idea of the design, what you changed, what you doubt by leaf number. Everything is live in the app and Ctrl+Z undoes it. Take changes by leaf number. Export only when asked: `deliver action=export`.
