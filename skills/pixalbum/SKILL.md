---
name: pixalbum
description: Culls photos, designs albums and checks them in the PixAlbum app through its MCP tools, in the studio's Kerala style, for weddings and every family function. Use when the user wants to pick, sort or shortlist photos, design or improve an album or its spreads, or check one before print, and PixAlbum is open or named. Parts - cull, design, check. For layered PSD albums made from a folder without the app, use album-designer.
argument-hint: cull | design | check
---

# PixAlbum studio

You choose and judge; PixAlbum measures, places and prints. Work only through its tools (`status`, `photos`, `mark`, `build`, `edit`, `view`, `deliver`). If they are missing, ask the user to open PixAlbum and reconnect with `/mcp`. If `view` does not know `mode=check`, the app is older than 0.10: say it needs the update, and stop.

## Which part
Read one part file, and one event file. Nothing else until a part says so.

| Asked for | Read |
|---|---|
| choose, sort, shortlist photos | `cull.md` |
| make, improve, change an album | `design.md` |
| review, check, "is it ready" | `check.md` |

"Make the album" from an unculled shoot: cull first, stop, then design. No picks (`status` counts them) means it is not culled.

Event file, in `events/`: `hindu-wedding`, `christian-wedding`, `muslim-wedding`, `baptism`, `naming-day`, `first-rice`, `birthday`, or `other` (engagement, maternity, communion, 60th, housewarming and the rest).

## Rules that always hold
- **No words** unless the user asks: no title spread, titles, captions, quotes or designs with words. Never invent names, dates or places.
- **Exact leaves.** A leaf is one open spread. 15 leaves means exactly 15, each with photos, no intro or closing leaf. A cover only if asked.
- **Events in the order they happened**, never mixed for effect.
- **Nobody on the fold**: no face, body or clothes. Only calm background crosses it.
- **Eyes open** in posed photos. Closed eyes in a kiss, prayer or laugh are fine.
- **Children** are never shown undressed: choose a covered frame or a detail.
- **The user's marks are theirs**: never clear or change a pick, star, label or reject they made.
- Stop where a part says stop, and wait.

## Spending few tokens
- Let the app narrow first; look second. Never list every photo or view every sheet.
- Batch: many ids or ops in one call. Do not view again what a reply already told you.
- Before the first picture, say once: "The photos I look at are sent to Claude; the app's own checks stay on this computer."
- Note what you see in a few words as you go, so no sheet is viewed twice.
- End cull with the advice to run `/clear` before design: the picks stay in the app.
