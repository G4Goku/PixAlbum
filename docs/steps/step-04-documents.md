# Step 4 — Album documents & presets

Goal: a reliable album file format and print presets, which the spread editor (Step 5), export (Step 6) and templates (Step 7) build on.
Done when: you can create an album, add and reorder spreads, save, reopen and undo 100 steps, all covered by tests. Size: M.

## Decisions
- **Undo history survives reopening** (owner): the last 100 steps per album are saved next to it, and dropped only when the album changed outside PixAlbum or after a format upgrade.
- **Built-in presets are a broad generic set** (owner), with no lab names:
  - square books: 6, 8, 10, 12 in;
  - portrait and landscape books: 8×10, 11×14, 12×15 in;
  - A4 and A3, portrait and landscape;
  - Indian sheets: 12×36, 12×30, 12×24, 12×18;
  - magazine 8.5×11 in.
  
  Users add their own sizes in the New album wizard.
- **Crate `album-doc`** holds the model, presets, edits and history, and storage; `album-core` stays small. No new dependencies.
- **Albums embed a full copy of their preset**, so editing or deleting a preset never moves a designed album.
- **Geometry is in millimetres** relative to the spread's trim box. Indian "12×36" is a 36×12 in sheet folding into two 18×12 in pages.
- **Ids are per-album numbers** from `next_id`: short, deterministic and diff-friendly.
- **Edits are data** (`Edit`, tagged `op`). Applying one returns its inverse, computed at apply time, and a plain label ("Moved spread 4 to 2"). Undo replays inverses; the same edits will serve MCP in Step 9.
- **Bundle layout:**
  - `albums/<id>.json`;
  - `albums/<id>.history.json`, stamped with the album's revision (on a mismatch the history is dropped);
  - versions in `snapshots/<id>/<ms>-<auto|manual>.json`, plain JSON with no codec.
- **Saving:** after every change a background saver writes the latest state (coalesced). It is flushed on album close, project close and app exit. Writes go to a temp file in the same folder, then `sync_all`, then rename.
- **Versions:**
  - an automatic one on the first open each day (the newest 30 are kept);
  - manual ones with a label (kept until deleted);
  - restoring is one undoable step;
  - deleting an album keeps a final version.
- **Step 4 UI is album-level:**
  - album list;
  - New album wizard (event → size → style);
  - spread strip (add, duplicate, delete, reorder);
  - undo/redo and versions.
  
  The canvas, frames and text are Step 5.

## Increments (each ends green)
0. Docs: this file; ACTION_PLAN link; system-design (diagram, bundle layout, model notes).
1. **Model, presets, catalogs, schema:**
   - `Album`/`Spread`/`Element`;
   - `Preset` with `check()` and geometry;
   - built-ins in `assets/presets/builtin.json`;
   - events and styles in `assets/`;
   - `SCHEMA_VERSION` with migrations and a committed v1 fixture.
2. **Edits + history:**
   - `Edit` ops (rename, add/insert/remove/duplicate spreads, reorder, background, style, replace all) with inverses and labels;
   - `History` (100 steps, revision);
   - seeded random round-trip tests.
3. **Store:**
   - list, create, open (recovering from the latest version), save (atomic), delete;
   - history file;
   - versions (auto daily, manual, retention, restore);
   - user presets;
   - `AlbumSession`.
4. **App + UI:**
   - commands, state, saver;
   - Design page (album list, album view with spread strip), New album wizard;
   - keys and palette for Design;
   - versions dialog.
5. **Check in the app:** wizard, spread edits, undo/redo across a reopen, versions, a killed app keeps the last edit; docs.

## Tasks
- [x] 0 Docs
- [x] 1 Model, presets, catalogs, schema: `album-doc` crate (`Album`/`Spread`/`Element` with tagged JSON, per-album ids, `check()`), `Preset` with `check()` and geometry (spread, bleed, fold, pixels), 21 built-ins in `assets/presets/builtin.json`, 36 event types and 12 styles in `assets/`, `album_from_json` (migration steps, refuses newer formats) and `album_to_json`; fixture `tests/fixtures/album-v1.json` guards the format.
- [x] 2 Edits + history: `Edit` (rename, add/insert/remove/duplicate/move spreads, reorder, background, style, replace all) resolved at apply time into exact redo edits (inserts with their ids, full reorders) plus inverse edits and plain labels; no-op edits record nothing, refused ones change nothing; `History` (100 steps), `AlbumSession` (one step per call, all-or-nothing, revision + saved state, drops a history that no longer fits). 500 seeded random sequences (12k steps) undo and redo exactly.
- [x] 3 Store, versions, user presets, session: `AlbumStore` in the bundle (`albums/<id>.json` + `<id>.history.json` stamped with the album revision; atomic writes with sync + rename retry; stray temp files cleaned on open), list with problems shown, create with a random id, open with recovery from the latest version (damaged file kept, notice returned), delete keeps a version; versions (`snapshots/<id>/`, auto on the first open each day after a change, newest 30 autos kept, manual kept, restore is one undoable step); `UserPresets` (custom sizes in `presets.json`). Done-criterion test: create, 100 saved edits, reopen, undo 100 steps back to the new album, redo to the end.
- [x] 4 App + UI: `Saver` in album-doc (background thread, coalesces states queued during a write, `flush` on album close, project close and app exit); commands `albums_*`, `album_*`, `album_version_*`, `preset_*`, `album_catalog` returning `AlbumView`, plus `AlbumSavedEvent`; Design page with album list (delete with confirmation), New album wizard (event, size with custom sizes and spread count, style and name), spread grid (click, Shift, Ctrl select; drag to reorder with the pointer; add, duplicate, delete, Alt+arrows), editable name, Saved state, undo/redo, versions dialog; Album palette group; page-scoped Ctrl+Z.
- [x] 5 Check in the app; docs

## Keys (Design page)
| Key | Action |
|---|---|
| ←/→, Home/End (Shift extends), click, Shift/Ctrl+click | Select spreads |
| Mod+A, Esc | Select all, clear the selection |
| Mod+Enter | Add a spread after the selection |
| Mod+D | Duplicate the selected spreads |
| Delete | Delete the selected spreads (undoable) |
| Alt+←/→, drag | Move the selected spreads |
| Mod+Z, Mod+Shift+Z / Mod+Y | Undo, redo |

## Results
Checked on 2026-12-23 in the dev app (Windows 11) on a 46-photo test project, reading the saved album file after each change:
- **Wizard:** search "kerala", then 12 × 12 lay-flat, 8 spreads, Royal Heritage and a typed name. A custom 11 × 17 in press book was saved to `presets.json`, listed under Your sizes and selected.
- **Spread edits:** each saved order matched:
  - Ctrl+D duplicates and selects the copy.
  - Shift+→ ×2 then Alt+→ moved [9 3 4] past 5.
  - Delete removed three.
  - Add spread lands after the selection.
  - Dragging spread 1 onto the right half of spread 3 put it third.
- **Undo/redo:** Ctrl+Z ×5 back to the new album; Ctrl+Shift+Z ×2. Rename (click the name) is one step.
- **Versions:** "First draft" saved. Restore is one step that keeps an automatic "Before restoring" version, and Undo takes it back.
- **Reopen:** after closing and reopening the project, Undo offered "Deleted 3 spreads" from the saved history; Redo was kept too.
- **Kill:** the app was force-killed about 0.4 s after Ctrl+D. The duplicate and its history were on disk (revision 18) and no temp files were left. After a restart, Undo offered "Duplicated spread 1".
- **Delete:** after confirmation the album left the list; a last version stayed in `snapshots/`.
- **Originals:** all 46 test files had the same hashes before and after, and nothing was written beside them.
- **Fixed during the check:**
  - dialogs focus a `data-autofocus` field once open;
  - the wizard starts blank each time, and each step starts at the top;
  - album details moved under the name;
  - no stray focus ring on spreads;
  - Ctrl+Enter adds a spread.
- **Tests:** album-doc has 47 unit and 5 schema tests, including the done criterion (create, 100 saved edits, reopen, undo 100 steps), 500 random edit sequences and the saver's coalescing. All Rust tests pass; Vitest runs 74 tests.

## Out of scope (later steps)
Spread canvas, frames, text, backgrounds beyond colour (Step 5); re-flow to another size, covers and spines (P1); importing/exporting preset files and lab profiles (Step 6); style tokens and templates (Step 7); MCP album tools (Step 9).
