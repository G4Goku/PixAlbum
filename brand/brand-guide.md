# PixAlbum brand guide (v2)

**Name:** PixAlbum · **Tagline:** *Design. Arrange. Cherish.*
**Logo:** supplied by the owner (`source/app-icon-original.png`, `source/loading-banner-original.png`) and redrawn here as vectors so it stays sharp at every size. v1 (sun over an open album) is archived in `archive/v1-sun-album/`.

![Brand board](preview.png)

## The mark
A photo frame (white, with a mountain and sun) whose left edge folds out like an album page, with a gold page flap behind it. It reads as "photo" and "album" at once.
- **On dark** (default): warm-white glyph, gold flap. **On light:** charcoal glyph, gold flap.
- **Mono ink / mono white:** one colour; the flap is separated from the frame by a knockout gap.
- Minimum size: 16 px (the app uses a simplified, flat icon at 48 px and below). Clear space: at least the height of the gold flap on every side.
- Don't: recolour the glyph, rotate it, add outlines, put it on busy photos without a dark tile, or stretch it.

## Colours
| Name | Hex | Use |
|---|---|---|
| Charcoal | `#151417` | App background, tile, logo on light |
| Ink | `#0F0E10` | Deepest background |
| Graphite | `#3A383F` | Tracks, borders, inactive controls |
| Slate | `#5B5862` | Secondary text on light |
| Mist | `#CFCDD2` | Secondary text on dark |
| Warm White | `#F7F1EB` | Glyph, primary text on dark |
| Gold | `#F8B929` | Primary accent: progress, focus, selected |
| Amber | `#F39C12` | Gradient start, hover |
| Sunbeam | `#FFC93C` | Gradient end, highlights |
| Ember | `#D9822B` | Deep accent, warnings |

The editor canvas keeps photo-neutral greys (`#1E1E1E`, `#2A2A2A`, `#3A3A3A`) so colour judgement is never tinted. Gold is for accents only.

## Type
**Poppins** (SIL OFL 1.1, files in `fonts/`). Wordmark: "Pix" SemiBold 600 + "Album" Regular 400. Tagline: Light 300 with wide tracking. UI: Poppins 400/500/600; Noto families for Indic scripts (later).

## Loading screen
`splash/splash.html` is a self-contained page (fonts embedded) that recreates the owner's banner. Use it as the Tauri splash window: 920 × 430 logical px, frameless, centred, not resizable.
- The app drives it with `window.pixSplash.set(progress, "status text")`, where progress runs from 0 to 1.
- Opened in a browser, it plays a short demo. `splash.html?progress=0.55&text=Loading%20templates...` renders a still frame.
- It respects "reduce motion". `splash/splash-preview.png` is a 2× screenshot.

## Files
| Path | What |
|---|---|
| `logo/mark-*.svg` | Mark: on-dark, on-light, mono-ink, mono-white |
| `logo/wordmark-*.svg`, `logo/lockup-{horizontal,stacked}-on-{light,dark}.svg` | Wordmark and lockups (text converted to outlines) |
| `logo/png/` | PNG lockups for docs and the web |
| `icon/app-icon.svg`, `app-icon-{16…1024}.png`, `app.ico` | App icon; 16–48 px use `app-icon-small.svg` |
| `icon/app-icon-macos.svg`, `app-icon-macos-1024.png` | macOS grid (824 px tile on 1024) |
| `splash/` | Loading screen and preview |
| `fonts/` | Poppins 300/400/600 woff2 + OFL licence |
| `source/` | Owner's original rasters (reference only) |

## Regenerate
All outputs come from `src/generate.mjs`. You need a folder with `opentype.js`, `@resvg/resvg-js` and `@fontsource/poppins` installed. Run:
```
node brand/src/generate.mjs <toolsDir> brand
```
To refresh the board's splash preview, run the generator, screenshot `splash.html?progress=0.55` at 920×430 @2x (headless Edge or Chrome), then run the generator again.

## Name check
"Pixyalbum" (an iOS photo-book app) sounds similar. Run the domain and trademark checks (IP India classes 9 and 42, USPTO, EUIPO) before any public launch.
