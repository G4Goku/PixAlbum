# Step 1 — Brand: name, logo, icon

Goal: a distinctive name we can own, and a logo that works from a 16 px taskbar icon to a printed album box.

## Decision (2026-12-23)
- **Name: PixAlbum**, chosen by the owner from the shortlist below. Known risk: "Pixyalbum" (iOS photo-book app) sounds similar, so the trademark and domain checks below must pass before public launch.
- **Logo (v2, final):** the owner supplied their own logo and loading banner. They are redrawn as vectors in `brand/` (icons, lockups, `splash/splash.html`); see `brand/brand-guide.md` and `brand/preview.png`. Tagline: *Design. Arrange. Cherish.* Font: Poppins (OFL).
- Logo v1 (sun/aperture over an open album) is superseded and archived in `brand/archive/v1-sun-album/`. The brief and palette below describe v1 and are kept for history.

## Naming criteria
1. Distinct in photo software. "Pix-", "Pic-" and "Smart-" names are crowded.
2. Easy to say and spell for English, Hindi, Malayalam and Tamil speakers.
3. Suggests story, album or print craft without being generic.
4. Short (≤ 10 letters); works as both an app name and a company name.
5. Domain and trademark available (class 9 software, class 42 SaaS).

## Shortlist (web search on 2026-12-23; this is not legal clearance)
| Name | Meaning | Similar products found | Verdict |
|---|---|---|---|
| **Storyfold** | Story + the album's centre fold; "unfold every story" | None | **Recommended**: distinctive, short, fits albums and storytelling |
| Albumora | Album + aura | None | Elegant, but sounds like many "-ora" brands |
| Spreadsmith | A craftsman of album spreads | None | Pro/craft tone; harder to pronounce |
| Lumifold | Light + fold | "LumaFold" (iPhone light app) | Too close, in the photo space |
| Pixfold | Pix + fold | "PicsFold", "Pixifold" apps | Crowded |
| PixAlbum (current folder name) | Pix + album | "Pixyalbum" (iOS photo-book app) | Generic, risk of confusion; "Pix-" is crowded (Pixellu, Pixieset, Pixpa) |

## Before locking the name
- [ ] Domain: .com, or .app / .studio (e.g. storyfold.app, getstoryfold.com)
- [ ] Trademark search: IP India (classes 9 and 42), USPTO, EUIPO, WIPO Global Brand Database
- [ ] Microsoft Store, Mac App Store, GitHub organisation, Instagram/YouTube handles

## Logo brief
- **Idea:** an open album seen from above, two pages meeting at the centre fold, with a small sun or aperture (light, photography, golden hour).
- **Must work:** at 16 px (simplified mark), in one colour, on dark and light backgrounds, as an app-icon tile (Windows/macOS), and as a wordmark (horizontal and stacked).
- **Mood:** premium, warm and calm. A craft tool for professionals, not a toy.
- **Starting palette** (finalised with the logo):
  - Ink `#15121C`: dark base, logo on light backgrounds
  - Paper `#F6F1E9`: warm white
  - Gold `#E2A64B` → Rose `#E0605E`: "golden hour" gradient, used for accents only
  - Photo-neutral greys for the editor (`#1E1E1E`, `#2A2A2A`, `#3A3A3A`), so colour judgement is never tinted
- **Type:** a display serif for the wordmark (e.g. Fraunces, OFL), Inter for the UI (OFL), Noto families for Indic scripts.

## Deliverables (in `brand/`)
- `logo/`: mark, wordmark, horizontal and stacked lockups (SVG), plus mono and reversed versions
- `icon/`: app-icon.svg, app-icon-1024.png (source for `tauri icon` in Step 2), PNGs from 16 to 512 px
- `brand-guide.md`: name, meaning, tagline, colours, type, clear space, minimum sizes, do's and don'ts
- `preview.png`: one brand board for quick review

## Tasks
- [x] Pick the name → PixAlbum
- [ ] Run the availability checks above (owner)
- [x] Logo mark, wordmark and lockups (v1)
- [x] Icon set, checked at 16 px (simplified mark for ≤ 48 px)
- [x] Brand guide and preview board
- [x] Replace "PixAlbum (working name)" across the docs
- [x] Owner supplied the final logo + loading banner → vector redraw (v2), splash page, brand guide v2
