# PixAlbum brand guide (v1, 2026-12-23)

![Brand board](preview.png)

## Name
- **PixAlbum**: one word, capital P and capital A. Not "Pix Album", "Pixalbum" or "PIX ALBUM".
- Said: *pix-AL-bum*.
- Tagline: **Every story, print-perfect.** Alternatives: "From thousands of photos to one perfect album." · "Albums that tell the whole story."

## The mark
A golden-hour sun rising from an open album. The sun is also a lens aperture.
- **Light**: photography, golden hour, the best moments.
- **The open album**: the story and the centre fold every spread is designed around.
- **The aperture**: a camera lens, and the "Pix" in the name.

The aperture lines appear only at large sizes. Icons at 48 px and below use a simplified mark (no aperture, no page edge, thicker pages).

## Files
| File | Use |
|---|---|
| `logo/lockup-horizontal-on-light.svg` / `-on-dark.svg` | Default logo: website header, documents, splash |
| `logo/lockup-stacked-on-light.svg` / `-on-dark.svg` | Square spaces, posters, about screen (with tagline) |
| `logo/wordmark-on-light.svg` / `-on-dark.svg` | Where the mark already appears nearby |
| `logo/mark-on-dark.svg` / `mark-on-light.svg` | Avatars, watermark of the app on proofs, favicons |
| `logo/mark-mono-ink.svg` / `mark-mono-white.svg` | One-colour use: embossing, foil stamping, fax-like prints |
| `logo/png/*.png` | Ready-made PNG exports of the lockups |
| `icon/app-icon.svg`, `icon/app-icon-1024.png` | App icon master (Windows/Linux) |
| `icon/app-icon-small.svg`, `icon/app-icon-16/24/32/48.png` | Small-size icons |
| `icon/app-icon-macos.svg`, `icon/app-icon-macos-1024.png` | macOS icon (padded tile per the macOS grid) |
| `icon/app.ico` | Windows icon, 16–256 px (small sizes use the simplified mark) |
| `src/generate.mjs` | Regenerates every file above |

**For Step 2:** run `pnpm tauri icon brand/icon/app-icon-1024.png`, then replace the generated 32 px and smaller PNGs and the `.ico` with the files from `brand/icon/` (those use the simplified small-size mark).

## Colours
| Name | Hex | Use |
|---|---|---|
| Ink | `#15121C` | Logo on light, dark brand surfaces, text |
| Paper | `#F6F1E9` | Logo on dark, light brand surfaces |
| Gold | `#F5C063` | Sun gradient top; highlights |
| Ember | `#EC8756` | Sun gradient middle; primary accent in the UI (buttons, focus) |
| Rose | `#E0585A` | Sun gradient bottom; warnings, secondary accent |
| Grey 900 / 800 / 700 | `#1E1E1E` / `#2A2A2A` / `#3A3A3A` | Editor and library backgrounds (neutral, no tint) |

- Sun gradient: top to bottom, Gold 0 % → Ember 50 % → Rose 85 %.
- In the app, brand colours are **accents only**. Areas around photos stay neutral grey, so colour judgement is never biased.

## Typography
| Role | Font | Licence |
|---|---|---|
| Wordmark, display headings | Fraunces SemiBold | OFL 1.1 |
| UI, body, tagline (uppercase, tracking +0.22 em) | Inter | OFL 1.1 |
| Indic scripts in UI and album text | Noto Sans / Noto Serif (Devanagari, Malayalam, Tamil, Telugu, Kannada, Bengali, Gujarati) | OFL 1.1 |

The wordmark is stored as outlines, so it never depends on an installed font.

## Clear space and minimum size
- Clear space on every side = the height of the capital **P** in the wordmark (for the mark alone: ¼ of its width).
- Minimum: horizontal lockup 120 px / 30 mm wide; stacked lockup 96 px / 24 mm; mark 16 px (simplified icon).

## Do / don't
- Do use the on-dark files on dark backgrounds and the on-light files on light ones.
- Do put the logo on a solid backdrop or the app tile when it sits over a busy photo.
- Don't recolour the sun (except the mono versions), stretch, rotate, outline or add shadows/glows to the logo.
- Don't rebuild the wordmark in another font or change the letter spacing.
- Don't show the aperture lines below 64 px; use the simplified icon.

## Before public launch
"Pixyalbum" (an iOS photo-book app) has a similar name. Before launch, search IP India (classes 9 and 42), USPTO and EUIPO, and secure the domain and social handles. The mark and wordmark are original work; Fraunces and Inter are OFL fonts, which may be used in logos.

## Regenerate
```
npm install --prefix <tools-dir> opentype.js @resvg/resvg-js @fontsource/fraunces @fontsource/inter
node brand/src/generate.mjs <tools-dir> brand
```
