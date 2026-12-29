# Step 12 — Local release (MVP)

Goal: an installed PixAlbum the owner uses for real work: design an album by hand, with Auto Build and with Claude Code, and export it for print. Windows only, unsigned, installed over the current copy.
Done when: the owner designs and exports a real album with the installed app. Size: M.

## Decisions
- **MVP scope** (owner, 2026-12-24): local only. No code signing, auto-update, licensing, accounts or macOS build; those come after the MVP.
- **Version 0.2.0** for the MVP release (0.1.0 is the copy installed on 2026-12-23, before Steps 6.6–9). One version in the workspace `Cargo.toml`, `tauri.conf.json` and the JS packages.
- **NSIS only** (`bundle.targets: ["nsis"]`): a per-user install in `%LOCALAPPDATA%\PixAlbum`, as now. The MSI is dropped: it adds a WiX download and a second installer nobody uses.
- **Install over the current copy only with the owner's OK**, at that moment, with the installed app closed. App data (`%APPDATA%\com.pixalbum.desktop`: recent projects, presets, settings, saved layouts, `mcp.json`), the previews cache and the projects stay; the installer touches only its own folder. Claude Code's registration keeps working (same port and token).
- **Sample project** (owner, 2026-12-25): made on demand, nothing bundled or downloaded. "Open sample project" writes ~40 generated colour-art photos (EXIF times over a day, a camera, XMP keywords, stars and labels) into `<PixAlbum folder>/Sample project/`, makes the project there, imports them and Auto Builds one album. The photos are abstract art, not people. The originals rule still holds: the sample writes only into its own new folder.
- **Crash-safe logging:** the daily log files exist (14 kept). A panic hook adds the panic's message, place and backtrace to the log before the default handler runs, so a crash in the release build (no console) leaves a trace. "Open logs" is already in Settings and the palette.
- **Help** is a dialog like Settings, not a fifth page: F1, the sidebar and the palette open it. It holds getting started, keyboard shortcuts (from the palette's command list, so they never drift), Claude Code, where files live, and About with the credits `licenses.md` requires (FreeType, IJG, the OFL fonts, Skia and the rest by licence).
- **No new dependencies.** The sample art uses `image` (already used).

## Increments
0. Docs: this file, the ACTION_PLAN link.
1. Release basics: version 0.2.0; NSIS only; the panic hook (with a test that a panic reaches the log file); `pnpm build`; the release exe started directly (not installed) for a smoke check: splash, main window, fonts found in the bundle, MCP listening. Installer size and build time noted.
2. Help and About: the Help dialog (F1, sidebar, palette), shortcuts from the command list, the credits. Tests: every palette command with a shortcut is listed; the credit lines are there.
3. Sample project: generated art in `album-imaging` (`sample.rs`, seeded, tested for size, EXIF and XMP), the app command (generate, make the project, import, Auto Build, open), a button on the Library's start screen and a palette command. Tests: the shoot's files and metadata; the command on a temp folder.
4. Performance and accessibility pass on the MVP screens in the release build:
   - times: start to window, project open, grid scroll (`scrollBench`), canvas drag (`canvasBench`), Auto Build, a 30-spread export;
   - keyboard through each screen, visible focus, labels on icon-only buttons, contrast of dim text, reduced motion;
   - fix what is found, each fix small.
5. Install and walkthrough: with the owner's OK, the installer over the current copy; in the installed app on the sample project: import → cull → Auto Build → edit by hand and over MCP → export to a scratch folder. Then the owner designs and exports a real album. Docs, STATUS, commit.

## Tasks
- [x] 0 Docs: this file, ACTION_PLAN link.
- [x] 1 Release basics
  - Result: version 0.2.0 (workspace `Cargo.toml`; `tauri.conf.json` takes the crate's version; the JS packages follow); NSIS only. `album_core::crash::install_panic_hook` appends each panic (UTC time, version, thread, place, message, up to 60 backtrace lines) to `crash.log` in the log folder at once, before the default hook, and logs it; past 1 MB the file becomes `crash.old.log`. Tested in its own process (a panic on a named thread, a second one appended, rotation). `pnpm build`: cargo 8 min 3 s (LTO, one codegen unit), `PixAlbum_0.2.0_x64-setup.exe` 17.9 MiB (the exe is 44.6 MiB with Skia; the fonts are 6.2 MB). The release exe, started directly: splash, then the Library with "PixAlbum 0.2.0" and no debug label, `fonts/` beside the exe, "PixAlbum starting version=0.2.0" and the MCP server listening in the log, `status` over MCP answers 0.2.0; app data and previews unchanged.
- [x] 2 Help and About
  - Result: `HelpDialog` (F1 everywhere, a sidebar button, palette "Help and shortcuts"): getting started, Claude Code, keyboard shortcuts by screen (`lib/help.ts` `SHORTCUT_SECTIONS`, drawn with `Kbd` in `HelpShortcuts`), your files with "Open logs", About with the version, the FreeType and IJG lines, the OFL families and the main licences. The text area takes the focus on open, so PageDown and the arrows scroll it. Tests: the palette's app shortcuts and every editor tool are listed, no key twice in a section, the credits match licenses.md. Checked in the dev app without a project.
  - For 12.4: clicking plain text in a dialog focuses the `<dialog>` and draws the gold focus ring round it.
- [x] 3 Sample project
  - Result: `album_imaging::sample` paints 40 photos (a sky, a sun or moon, three hill layers; four chapter palettes: morning peach, ceremony gold, family teal, evening violet; every fifth a portrait; 3000 × 2000, 23 MB in all) with EXIF times on 14 June 2026 in four groups, the camera "PixAlbum Sample", and XMP keywords (family, couple, decor), stars on 13 and green labels on 6. The metadata writers moved from `testkit` to `embed.rs`. The app's `sample_project_open` writes them (on up to 8 threads, each through a `.tmp` file) into `<PixAlbum folder>/Sample project/photos`, makes `Sample.pxa` and opens it; the UI imports them, waits for the job and calls `sample_album_build` (Sample wedding: 12 × 12 in, Royal Heritage, Auto Build from every photo, one undo step), then opens Design. A sample already there is only opened. "Try the sample project" on the Library's start screen, "Open sample project" in the palette, a line in Help. `examples/sample_shoot` writes the shoot and a contact sheet for judging the art. Checked in the dev app (`PIXALBUM_SAMPLE_DIR`, debug builds only): 40 photos imported, 9 spreads, preflight 0 errors and 1 PPI warning, Ctrl+Z undid the build, a second open made nothing new, MCP `status` read 40 photos; app data restored.
- [x] 4 Performance and accessibility pass
  - Result: measured on the 0.2.0 release exe started directly (not installed), on a 500 × 24 MP stand-in shoot (`make_bench_shoot`, imported with `import_bench`), with the album built and exported over MCP:

    | Measure | Target | Result |
    |---|---|---|
    | Start to main window | < 2 s | 2.06 s warm, 2.32 s first run, before the fix; after it 1.36–1.46 s warm, 1.88 s first run |
    | Project open | instant | 0.7 s from starting the click helper, most of it the helper itself; 1 ms in the reopen bench |
    | Previews | – | 500 in 28.1 s, the first after 0.68 s |
    | Grid scroll at 3,000 px/s | 60 fps | 142 fps, 0 of 265 frames late |
    | Canvas drag, 30 photos | 60 fps | 142 fps at fit, 139 fps at 200 % (1 and 3 late) |
    | Auto Build | – | 500 photos to 30 spreads of 12 × 36 in, 349 ms over MCP |
    | Export, 30 spreads of 12 × 36 in, 300 dpi JPEG | – | 48.5 s (1.6 s a spread) |

    The start-up time was the splash's floor (900 ms on screen + the 350 ms bar), not work: the log's new `perf: UI ready after N ms` reads 47–77 ms. The floor is now 500 ms. Accessibility (a code scan and Tab walks through the Library, editor, Export, Settings): focus is visible, icon-only buttons are labelled, reduced motion is handled in `theme.css`. Fixed: the editor's Photos panel was one Tab stop per photo (500) with the ring clipped by `content-visibility`; it is now one stop with an inset ring, the arrow keys move between photos (`nextTile`) without nudging the selection. Clicking text in a dialog no longer rings the dialog. Placeholders use `text-dim` (6.1:1, was 3.3–3.9:1). The Auto Build form's select and inputs have names. All checked in the release build.
- [x] 5 Install and walkthrough (the owner's own album still to come)
  - Result (2026-12-25, owner's OK): the 0.2.0 installer run silently over 0.1.0 (exit 0); `fonts/` now beside the exe; app data, previews and the Claude Code registration unchanged (same port and token). First start of the installed exe 2.8 s (most of it before the app's code runs, as for any new exe), UI ready 152 ms after the splash. Walkthrough in the installed app: "Try the sample project" made, imported and Auto-Built the sample in 4.3 s (photos 4.2 s, import 0.06 s, build 0.04 s; 27 s in a debug build) in `<home>\PixAlbum\Sample project` (Documents is cloud-synced); a pick and a rating in the Library; a layout applied by hand on spread 3; `edit layout s4 next` over MCP (133 ms); preflight 0 errors, 1 warning; `deliver` exported 9 spreads of 12 × 12 in to a scratch folder in 24 s, with the title in Playfair Display (the bundled fonts work in the install) and frames, shadows and the linen texture as in the editor. The sample project stays, as the owner chose.
  - Found: the Cull page said "Needs photos in the library first." with photos in the project. It now says automatic culling comes later and its button goes to the Library, where culling works. In the next build.
  - Notes: the one PPI warning is a portrait sample photo (2,000 px wide) cropped into a large landscape frame; real 24 MP photos would pass, so the sample keeps its size. Textured backgrounds make exports slower (2.7 s a 12 × 24 in spread, against 1.6 s for a plain 12 × 36 in one in the bench), as the texture is drawn for every pixel.

- [x] 0.3.0 (2026-12-25, owner's request): Step 8A in the installed app (photo checks, the Cull page, score-aware Auto Build). `pnpm build` 6 min 8 s (cargo 5 min 40 s), `PixAlbum_0.3.0_x64-setup.exe` 18.03 MiB; run silently over 0.2.0 (exit 0). App data unchanged (same Claude Code port and token); "PixAlbum starting version=0.3.0" in the log; MCP `status` answers 0.3.0; no debug label. **Projects opened in 0.3.0 get catalog schema 2 (an added `analysis` table) and no longer open in 0.2.0.** The 0.2.0 installer stays in the build folder.
- [x] 0.4.0 (2026-12-29, owner's choice after 10A): re-flow ("Copy at another size") and all of Step 10A (photo adjustments and looks, project looks, colour-consistency check, masks, blends and brush edges, ornaments and foils, the cover, soft-proof, PDF/X-4) in the installed app. `pnpm build` 18.59 MiB `PixAlbum_0.4.0_x64-setup.exe`; run silently over 0.3.0 (exit 0, 3 s). The 0.3.0 app had to be ended first (it sat minimized, with no project open; ended with the owner's OK): a silent install over a running app would fail. App data and previews unchanged (same Claude Code port and token); "PixAlbum starting version=0.4.0", UI ready after 86 ms; MCP `status` answers 0.4.0. No schema change since 0.3.0 (album schema 1, catalog schema 2), but albums using 10A features lose them if saved again in 0.3.0.

## Notes
- The 0.1.0 install has no `fonts/` folder (fonts became a bundle resource in Step 6.6), so its export and contact sheets fall back; 0.2.0 fixes that.
- Release builds of `album-render` need `SKIA_BINARIES_URL` (step-05 Notes).
