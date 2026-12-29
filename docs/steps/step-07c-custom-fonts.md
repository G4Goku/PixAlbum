# Step 7C — Your own fonts

Goal: the owner adds `.ttf` and `.otf` files and uses them for text in any album.

## Decisions (owner, 2026-12-29)
- A font is added once and works in every project; each project also keeps a copy of the fonts it uses.
- Normal fonts only: Latin and Unicode Indian scripts. No old ML-TT (ASCII) Malayalam fonts and no converter.

## How it works
- **Files:** `<app config>/fonts/` (every project) and `<project>.pxa/fonts/` (copies). A file is stored as `<name>-<hash of its bytes>.ttf`, its id everywhere, so a changed font is another id. The project's copy goes first, style by style. The album saver makes the copies (`keep_used_fonts`), so every edit counts, Claude's too.
- **Names:** `album-doc/src/sfnt.rs` reads the family, the style (regular, bold, italic, bold italic) and whether the font is variable, with every offset checked. A style that is none of the four ("Light") is a family of its own ("Montserrat Light").
- **Refused, with the reason:** `.ttc`, `.woff`, damaged files, files over 30 MB, a bundled family's name, symbol fonts without standard letters (Wingdings).
- **Same drawing in editor and export:** many fonts contradict themselves, and DirectWrite (export) and FreeType (CanvasKit) believe different tables. `prepare_font` sets the line height and the style marks the same for both, in memory; export reads its fonts through it and `/font/<id>` serves the editor through it. Each own file is registered under its id, so Skia never picks a style by a wrong weight.
- **Missing font:** the album opens, the text draws in Poppins, the Text panel says so, and the export check warns (`MissingFont`) once a spread for each font.
- **Export:** only pictures of the text leave the app, never the font file. Own font files count in a spread's resume key.
- **Claude:** `text s3 1 font="My Font"`; `status` lists own fonts (at most 20); an unknown font's error names them.

## Limits
- A variable font draws at its default weight.
- Fonts installed in Windows are not listed; their files can be added.
- An album style's title font for Auto Build stays a bundled one.

## Tasks
- [x] A Core and export: reading, folders, copies, renderer, preflight, resume key; golden and parity scene 21 (`text-own-fonts`)
- [x] B Editor: picker group and Add fonts…, missing-font note, Settings → Your fonts, palette, `/font/<id>`
- [x] C Claude's text op and `status`; docs

## Results

Checked 2026-12-30; in the installed app since 0.7.0.

- **Tests:** 708 Rust, 291 UI, 19 renderer (parity scene 21 included), clippy, format, typecheck and biome clean. The other goldens did not change.
- **Real fonts, editor against export:** Arial, Georgia, Calibri, Impact, Gabriola, Ink Free, Segoe Script, variable Bahnschrift and an OpenType (CFF) `.otf`: the same widths, SSIM about 0.95–0.997, the rest is edge smoothing. `.otf` stays supported.
- **Live, in a separate test identity:** seven files added in 75 ms, Wingdings and a second Poppins refused by name; a font picked in 102 ms; one undo step for each change; the list survives a restart. The project held copies of exactly the used files.
- **Removed font:** a font an album uses stays as "in this project only"; the album drew and exported in it.
- **Missing font** (absent from both folders): the album opened, drew in Poppins, and the Text panel and the Export check both named the font.
- **Not driven by a test:** the Windows file dialog itself; the add command was called with paths.
