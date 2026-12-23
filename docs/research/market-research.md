# Market research: album design, culling, print specs

Researched 2026-12-23. This is background for product decisions; open it only when a task needs these facts. Vendor claims are marked as such.

## Key findings
1. **SmartAlbums is the speed benchmark.** It has Auto Build (machine-learning "Smart Grouping" plus metadata), a story-first Timeline, 170+ built-in lab specs with safety checks, cloud proofing, PSD/IDML export and Adobe sync. Its pages show no culling, no face/people intelligence and no event-specific story logic.
2. **Fundy Designer sells breadth.** It covers albums, wall art, cards and slideshows; the v11 Design Wizard designs all of them in one step. It adds AI skin retouching and an online proofer. Reviewers mention a steep learning curve and high cost (Pro Suite ~US$290/yr).
3. **Culling is a separate product category.** Aftershoot, Narrative Select, FilterPixel, Imagen and Lightroom's Assisted Culling flag blur, closed eyes, exposure and duplicates. No mainstream album tool combines culling, story and design in one offline app. **That is our main opening.**
4. **India is big and under-served by modern tools.** Karizma says 50 lakh albums a year are designed and printed through its 170 partner labs, and 1 lakh photographers use Karizma Designer. Many designers still build albums in Photoshop with PSD templates. Sheet sizes like 12×36 (two 12×18 pages) are common. Ceremony-aware templates and correct Indic-script typography are rare.
5. **Print specs differ per lab,** so they must be data (presets) that are checked automatically before export.

## SmartAlbums (reference product)
The company was renamed from Pixellu LLC to SmartAlbums Inc. in 2026 (release notes).

| Area | What it offers (their names) |
|---|---|
| Auto design | Auto Build ("Storytelling on autopilot"): Smart Grouping with machine learning plus camera metadata |
| Workflow | Story-First Design / Timeline: cut between photos and spreads build themselves; Designer View for detailed edits |
| Design | Photos, frames, text, colours, backgrounds; Pattern Browser; focus points, opacity, borders, colour tones; cover design; custom template libraries; photo search; Project Manager |
| Print | Automated print specs, margins and bleeds; 170+ lab specifications; "smart safety checks"; vendor pays for reprints caused by the software |
| Export | PSD and IDML for finishing in Photoshop or InDesign |
| Proofing | One share link, comments pinned to spreads, one-tap approval, tracking of the approved version; gallery integration (Import Favorites, "Request Album") |
| Integrations | Edit in Adobe apps with instant sync |
| Pricing | Subscription (from ~US$16/mo per Capterra); 14-day trial with watermarked exports |

**Gaps we can fill:** photo-selection AI, people and VIP coverage, event blueprints, Indic typography, offline proofing, local-only privacy, re-flow to other album sizes, and Claude/MCP automation.

## Other album tools
| Tool | Model | Notable | Weak spots (per sources) |
|---|---|---|---|
| Fundy Designer v11 | Desktop; ~$24/mo or $499 one-time; Pro Suite ~$290/yr | Design Wizard (album + wall art + cards at once), wall art previewed on the client's walls, AI skin retouch, AI beat-matched slideshows, online proofer, 150+ labs | Steep learning curve and cost; few fully integrated labs; no template marketplace |
| DgFlick Album Xpress | Desktop (Windows/Mac), licence | Page / spread / split-spread styles, templates, custom sizes, many languages | Older, template-driven workflow |
| Karizma Designer (India) | Tied to Karizma partner labs | Huge Indian network, wedding-album focus | Locked to one lab network |
| Pic-Time | Cloud galleries + album designer | "Album Starter": automatic album drafts from every delivered gallery | Cloud only; tied to its galleries |
| Zno Designer | Cloud | "Create Storyline" automatic design | Cloud; tied to Zno printing |
| PikPerfect | Design service + online editor | Human designers or editor with templates and AI assistant; up to 5,000 photos per album; asks for 300 DPI sRGB JPEG | Service model, not a pro desktop tool |
| Album XS, LumaPix FotoFusion, lab designers (Queensberry, QtAlbums) | Mixed | Auto creation (Album XS); free lab-owned designers | Niche or lab-locked |
| Photoshop / InDesign | Manual | Full control; PSD templates are the default in India | Slow; no automation or story logic |
| Lightroom | Book module + Assisted Culling | AI culling: subject- and eye-focus scores (default threshold 50), eyes open, exposure; batch actions | Book module is basic |

## AI culling landscape
- **Common checks:** blur / subject focus, eye focus, eyes closed, exposure, duplicates and bursts (grouping plus side-by-side survey), "highlights".
- **What stands out:**
  - Aftershoot "Highlights": well composed, smiling, sharp, eyes open. A reviewer saw tilted faces misread as closed eyes.
  - Narrative Select: traffic-light indicators for face focus and eye state; groups similar shots; leaves ratings to you.
  - FilterPixel: buckets (Blurry, Closed Eyes, Duplicates) and a Survey Mode.
  - Imagen: says it tells a kiss or embrace apart from a blink (vendor claim).
  - Lightroom: strictness sliders; eyes-open check; filters can be combined.
- Accuracy claims of 98–99 % come from vendors. We measure on our own labelled set.

## Print specifications (always confirm with the lab)
| Item | Typical value | Notes |
|---|---|---|
| Resolution | 300 DPI at print size | Some labs accept 240 or 200. Labs cannot see when a small original was upscaled, so we warn per photo (effective PPI). |
| Colour | sRGB JPEG, maximum quality | Some accept Adobe RGB or TIFF. Press printers may want PDF/X (CMYK). |
| Bleed | None (safe margin only) up to 0.125" (3 mm) per side; some press books use overbleed (e.g. 20.25×10.25 for a 10×10 spread) | Full-bleed photos must reach the file edge; the outer ~0.25" may be trimmed |
| Safe area | Text and logos ≥ 0.25" from the edge; 0.75–1" borders for non-bleed photos | |
| Gutter | Keep faces and text out of the centre-fold band | Width depends on binding (layflat vs press-printed) |
| Spread | Two pages side by side: a 10×10 album has 20×10 spreads | Some labs want page-split files |

Pixel sizes at 300 DPI, without bleed:

| Album | Spread (inches) | Pixels |
|---|---|---|
| 8×8 | 16×8 | 4800 × 2400 |
| 10×10 | 20×10 | 6000 × 3000 |
| 12×12 | 24×12 | 7200 × 3600 |
| 12×36 sheet (India) | 36×12 | 10800 × 3600 |
| 12×30 sheet | 30×12 | 9000 × 3600 |
| 12×24 sheet | 24×12 | 7200 × 3600 |

Example with bleed: a 12×36 sheet with 0.125" bleed on every side is 36.25×12.25 in = 10875 × 3675 px.

## What this means for us
- **Must match:** fast auto design, timeline cuts, layout suggestions and swaps, lab presets with safety checks, proofing, PSD export, Photoshop sync.
- **Must beat:** selection AI inside the same app; people and moment coverage; face-safe crops and gutters; event blueprints for Indian and other ceremonies; Indic typography; an original-quality guarantee with a visible export report; offline proofing; re-flow to parent albums; a Claude Code co-pilot.

## Sources
- SmartAlbums: [home](https://www.smartalbums.com/) · [features](https://www.smartalbums.com/features/) · [what's new](https://www.smartalbums.com/smartalbums/whatsnew/) · [proofing](https://www.smartalbums.com/smartalbums/proofing/) · [blog: what's new](https://www.smartalbums.com/blog/new-smartalbums/) · [Capterra](https://www.capterra.com/p/188373/SmartAlbums/) · [custom sizes](https://help.smartalbums.com/article/821-custom-sized-album)
- Fundy: [Digital Camera World review](https://www.digitalcameraworld.com/reviews/fundy-designer-v11-pro-suite-review) · [Fstoppers review](https://fstoppers.com/reviews/streamlining-photographer-creativity-fundy-designer-11-656601) · [v11 release](https://prnewswire.com/news-releases/fundy-software-releases-fundy-designer-v11-to-rave-reviews-302043190.html) · [SLR Lounge comparison](https://www.slrlounge.com/fundy-designer-vs-albumworks-which-is-the-best-album-design-software-for-your-photography-business/)
- DgFlick: [Album Xpress manual](https://www.manualsdir.com/manuals/585773/dgflick-albumxpress.html?page=10) · [Adorama listing](https://www.adorama.com/iswdgfae.html)
- Karizma: [IndiaMART page](https://m.indiamart.com/karizma/templates.html)
- Pic-Time: [Album Starter](https://www.slrlounge.com/pic-time-launches-album-starter-automatic-album-drafts-from-every-delivered-gallery/) · [album designer 2.0](https://blog.pic-time.com/features/pic-time-2-0-next-gen-album-designer/)
- Zno: [Create Storyline](https://support.zno.com/hc/en-us/articles/31613953761943-How-does-Create-Storyline-help-me-design-my-book) · [book specs](https://support.zno.com/hc/en-us/articles/360009449454-Where-can-I-get-book-specs-for-designing-my-album-in-an-external-program)
- PikPerfect: [DIY launch](https://prnewswire.com/news-releases/pikperfect-makes-premium-quality-photo-albums-more-accessible-with-launch-of-diy-service-302139208.html) · [listing](https://freedom251.com/apps/pikperfect/)
- Culling: [Digital Camera World guide](https://digitalcameraworld.com/buying-guides/best-photo-culling-software) · [DIYP 2025](https://www.diyphotography.net/best-ai-photo-culling-tools-2025/) · [Imagen roundup](https://imagen-ai.com/post/best-ai-photo-culling-tools-photographers/) · [Adobe Assisted Culling](https://helpx.adobe.com/au/lightroom-classic/desktop/organize-photos-in-lightroom-classic/assisted-culling.html)
- Print specs: [Red Tree Albums](https://redtreealbums.helpscoutdocs.com/article/60-trim-gutter-and-file-size) · [QT Albums](https://qtalbums.reamaze.com/kb/how-to-design/design-guidelines) · [Zook Binders](https://zookbinders.freshdesk.com/support/solutions/folders/27000033357) · [spread checker](https://flaviocopes.com/apps/tutorials/check-wedding-album-spreads-send-lab-mac/) · [Prodigi](https://www.prodigi.com/blog/photo-books-technical-guide) · [Queensberry sizes](https://queensberry.com/book-and-album-sizes) · [WHCC templates](https://www.whcc.com/ordering/downloads/)
