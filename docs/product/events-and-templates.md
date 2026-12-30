# Events, story blueprints & templates

## Event catalog (v1 targets)
| Group | Events |
|---|---|
| Weddings | Hindu (North Indian, South Indian, Kerala), Christian, Muslim (Nikah, Walima), Sikh (Anand Karaj), Western/civil, destination |
| Wedding-related | Engagement, pre-wedding / save-the-date, Haldi, Mehendi, Sangeet, reception |
| Family milestones | Maternity, baby shower (Seemantham, Godh Bharai), newborn, naming ceremony, first rice feeding (Annaprashan, Choroonu), birthdays, anniversaries, thread ceremony |
| Portraits | Family, couple, fashion shoot, graduation |
| Corporate & institutions | Conference, award night, product launch, school/college yearbook |
| Celebrations | Festivals (Diwali, Onam, Christmas, Eid), concerts, sports days |
| Other | Travel, memorial/tribute |

Ceremony names and order differ by region and family. Every blueprint is validated with working photographers before release.

## Story blueprints
A blueprint describes how an event's album usually flows. It drives chapter order, the moments to look for (zero-shot prompts for the image model), coverage checks and title pages. Blueprints are data files (YAML), so new events need no code.

```yaml
id: wedding.hindu.kerala
name: Kerala Hindu wedding
chapters:
  - id: getting-ready
    title: Getting ready
    look_for: ["bride getting ready", "jasmine flowers in hair", "gold jewellery close-up"]
    spreads: [2, 4]            # min, max
  - id: muhurtham
    title: Muhurtham
    must_have: [thali-tying, garland-exchange]
    look_for: ["groom tying the thali", "couple exchanging garlands", "nilavilakku lamp"]
    spreads: [3, 6]
  - id: sadya
    title: Sadya
    look_for: ["banana leaf feast"]
    spreads: [1, 2]
  - id: portraits
    title: Portraits
    people: [bride, groom]
    spreads: [3, 6]
title_page: { text: "{bride} & {groom}", sub: "{date} · {venue}" }
```

## Style families
| Style | Look |
|---|---|
| Minimal Classic | White/ivory, generous margins, thin keylines, 1–3 photos per page |
| Editorial | Magazine grids, bold serif headlines, pull quotes |
| Fine Art | Airy, film borders, muted backgrounds, small captions |
| Royal Heritage | Deep jewel colours, gold-foil ornaments, arch/jharokha frames |
| Modern Bold | Full-bleed heroes, overlaps, strong colour blocks |
| Cinematic | Letterbox frames, dark backgrounds, widescreen panoramas |
| Collage | Dense mosaics, mixed sizes, tight gaps |
| Vintage | Paper textures, sepia/B&W, deckled edges |
| Boho Botanical | Floral line art, earthy palette |
| Festive | Mandala and paisley motifs, vivid palettes (Haldi yellow, Mehendi green) |
| Kids & Playful | Rounded frames, stickers, bright palette |
| Corporate Clean | Brand colours, strict grid, captions |

The first release ships 6 of these (Step 7); the rest follow.

## Template model
A template = **layout × style × metadata**, combined at runtime. A few hundred layouts × 12 styles give thousands of designs without drawing each one by hand.

**Layout** is a split tree: rows and columns of photo slots. The style supplies gaps and margins, so spacing sliders reflow any layout. Free-form layouts (absolute frames, for creative designs) are a second kind.

```json
{
  "id": "s3-hero-left",
  "scope": "spread",
  "photos": 3,
  "signature": "L PP",
  "layout": { "row": [
    { "slot": 1, "role": "hero", "bleed": "outer" },
    { "row": [ { "slot": 2 }, { "slot": 3 } ] }
  ]},
  "tags": { "events": ["*"], "density": "airy" }
}
```
`signature` lists the orientation each slot fits best: L = landscape, P = portrait, S = square.

**Style** is a set of tokens:

```json
{
  "id": "royal-heritage",
  "gap_mm": 6, "margin_mm": 18,
  "background": { "type": "texture", "asset": "silk-ivory", "tint": "palette.light" },
  "border": { "width_mm": 0.6, "color": "#C9A24A" },
  "shadow": { "blur_mm": 2, "opacity": 0.25 },
  "type": { "title": "display-serif-600", "body": "ui-sans-400", "indic": "noto-serif-malayalam" },
  "ornaments": ["arch-frame", "gold-corner-1"],
  "palette_rule": "dominant dark from photos + gold accent"
}
```

**Rules applied to every layout:** faces stay inside frames and out of the gutter; frames cross the fold only when the layout allows it (layflat panoramas); photos must meet the preset's minimum PPI; crop loss is minimised.

## Where templates come from
1. A hand-designed seed set (~150 layouts covering 1–12 photos, page and spread).
2. A procedural generator (justified rows, grids, golden-ratio splits, hero + supporting).
3. Spreads users save, and imported template packs.
4. Claude, from a text brief via MCP, checked against the same rules.

All templates are our own work. We do not copy other vendors' templates or PSD packs.
