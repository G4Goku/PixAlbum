# Cull: from a shoot to the picks

**Need:** the function, and the leaves ordered (ask for both in one message if missing). Read its event file.

**How many:** photos a leaf × leaves, and about 10 % spare. Weddings 6 a leaf, children's functions 4, couple albums 3. When torn, keep the good photo: this studio likes fuller selections.

## 1. Let the app narrow
`status`. If photos are still being checked, `status wait_s=20`. Call the number wanted W; the shortlist is S = 2.5 × W, at most 400.

`view where="shortlist:S"`, then `spreads=37-72` and so on, 36 photos a sheet, two sheets a turn. The app has left out rejects, faults and extra burst shots, and spread the rest over the day. It always keeps the user's picks and stars.

## 2. Look and note
After each sheet write one line per event: the ids to keep, `!` for a possible hero, `?` for a doubt.

Judge in this order: 1 feeling, 2 eyes and expression, 3 light, 4 hands and body lines, 5 a clean background, 6 sharpness. A slightly soft photo with real feeling beats a sharp empty one, but not large.

For every event keep one wide view of the place, a medium of the act, a close one of feeling, and a detail. For a ritual keep each step. Of two alike keep one, unless they are posed then laughing.

## 3. Look close, only where it matters
Sheet photos are too small to judge eyes. `view where="id:p12,p40,p41,p44"`: up to 4 single people or couples, or 1 or 2 large groups. Only for heroes, posed groups and `?`. About one close look for every 15 picks.

Closed eyes or a hidden face in a posed photo: find another frame of the moment. Extra burst shots are not on the shortlist: `photos where="time:16:05..16:08 and not flag:reject" fields=id,score,issues,dup`, then look close.

## 4. What is missing
Go through the must-haves of the event file. For one that is missing, search its time as above, soft and dark photos too. Still missing or poor: tell the user, do not fill in silently. Parents, grandparents, siblings and clergy are never dropped quietly.

## 5. Mark
First `photos where="flag:pick or rating>=1" fields=id,flag,rating limit=200`: these marks are the user's.
- `mark ids=[…] flag=pick` for all picks in one call.
- `mark ids=[…] rating=5` for the heroes the user has not starred: one or two an event, wide or tall enough to fill a page.
- Never set reject.

## 6. Stop
Tell the user, briefly: picks per event, heroes, what is missing or doubtful with ids, and that Library with the Picks filter shows them. `mark undo=true` takes a mark back, last first. Then: "Change what you like. When you are happy, `/clear` and `/pixalbum design`."
