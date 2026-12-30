/**
 * What the Help dialog shows: keyboard shortcuts by screen and the credits. Shortcuts use the
 * palette's format ("Mod+K"), so `Kbd` draws them; `help.test.ts` checks them against the
 * palette and the editor's tools.
 */

export interface ShortcutRow {
  /** One or more shortcuts that do the same thing, e.g. ["Mod+Shift+Z", "Mod+Y"]. */
  keys: string[];
  what: string;
}

export interface ShortcutSection {
  title: string;
  rows: ShortcutRow[];
}

export const SHORTCUT_SECTIONS: readonly ShortcutSection[] = [
  {
    title: "Everywhere",
    rows: [
      { keys: ["Mod+K"], what: "Search commands" },
      { keys: ["Mod+N"], what: "New project" },
      { keys: ["Mod+O"], what: "Open project" },
      { keys: ["Mod+1–4"], what: "Library, Cull, Design, Export" },
      { keys: ["Mod+,"], what: "Settings" },
      { keys: ["F1"], what: "This help" },
    ],
  },
  {
    title: "Library and Cull",
    rows: [
      { keys: ["0–5"], what: "Stars (0 clears them)" },
      { keys: ["6–9"], what: "Red, yellow, green or blue label" },
      { keys: ["P", "X", "U"], what: "Pick, reject, unflag (with Shift: and move on)" },
      { keys: ["Space", "Enter"], what: "Open the photo large" },
      { keys: ["C"], what: "Compare the selected photos" },
      { keys: ["I"], what: "Photo details, in the large view" },
      { keys: ["G", "Esc"], what: "Back to the grid" },
      { keys: ["Mod+A"], what: "Select all" },
      { keys: ["Mod+Z"], what: "Undo" },
      { keys: ["Mod+Shift+Z", "Mod+Y"], what: "Redo" },
    ],
  },
  {
    title: "Album (all spreads)",
    rows: [
      { keys: ["←", "→"], what: "Move between spreads (with Shift: select)" },
      { keys: ["Home", "End"], what: "First or last spread" },
      { keys: ["Enter"], what: "Open the spread in the editor" },
      { keys: ["Mod+Enter"], what: "Add a spread after the selection" },
      { keys: ["Mod+D"], what: "Duplicate the selected spreads" },
      { keys: ["Delete"], what: "Delete the selected spreads" },
      { keys: ["Alt+←", "Alt+→"], what: "Move the selected spreads" },
    ],
  },
  {
    title: "Spread editor",
    rows: [
      { keys: ["F", "F11"], what: "Full screen, and back" },
      { keys: ["Tab"], what: "Hide or show the panels" },
      { keys: ["F6"], what: "Go to the top bar's buttons with the keyboard" },
      { keys: ["V"], what: "Select" },
      { keys: ["K"], what: "Photo frame" },
      { keys: ["T"], what: "Text" },
      { keys: ["R", "E", "L"], what: "Rectangle, ellipse, line" },
      { keys: ["H"], what: "Hand: drag to move around" },
      { keys: ["Z"], what: "Zoom: click in, Alt+click out, or drag sideways" },
      { keys: ["Space"], what: "Hold and drag to move around, with any tool" },
      { keys: ["Mod+Space"], what: "Hold and click to zoom in, with any tool (with Alt: out)" },
      { keys: ["Mod+Wheel", "Alt+Wheel"], what: "Zoom at the pointer" },
      { keys: ["Mod+0"], what: "Fit the spread" },
      { keys: ["Mod+1"], what: "Actual size" },
      { keys: ["Mod+=", "Mod+-"], what: "Zoom in or out" },
      { keys: ["Mod+;"], what: "Show or hide guides" },
      { keys: ["Mod+Shift+Y"], what: "Proof colours for the export profile" },
      { keys: ["PageUp", "PageDown"], what: "Previous or next spread (the cover comes first)" },
      { keys: ["Arrows"], what: "Nudge (with Shift: 10 mm)" },
      { keys: ["[", "]"], what: "Back or forward one step (with Ctrl: all the way)" },
      { keys: ["Mod+C", "Mod+X", "Mod+V"], what: "Copy, cut, paste" },
      { keys: ["Mod+Alt+C", "Mod+Alt+V"], what: "Copy or paste the style" },
      { keys: ["Mod+G", "Mod+Shift+G"], what: "Group or ungroup" },
      { keys: ["Mod+Shift+L", "Mod+Shift+H"], what: "Lock or hide" },
      { keys: ["Enter"], what: "Crop the photo or edit the text" },
      { keys: ["Esc"], what: "Clear the selection, leave full screen, then back to all spreads" },
    ],
  },
];

/** Credit lines the licences ask for, word for word (docs/architecture/licenses.md). */
export const REQUIRED_CREDITS: readonly string[] = [
  "Portions of this software are copyright © The FreeType Project (www.freetype.org). All rights reserved.",
  "This software is based in part on the work of the Independent JPEG Group.",
];

/** The bundled font families (assets/fonts/fonts.json), all under the SIL Open Font License 1.1. */
export const FONT_FAMILIES: readonly string[] = [
  "Allura",
  "Cormorant Garamond",
  "Great Vibes",
  "Lora",
  "Montserrat",
  "Noto Sans (Bengali, Devanagari, Gujarati, Gurmukhi, Kannada, Malayalam, Tamil, Telugu)",
  "Playfair Display",
  "Poppins",
];

/** Main open-source parts and their licences. */
export const LICENCES: readonly { name: string; licence: string }[] = [
  { name: "Skia", licence: "BSD-3-Clause" },
  { name: "Little CMS", licence: "MIT" },
  { name: "Tauri", licence: "MIT or Apache-2.0" },
  { name: "React", licence: "MIT" },
  { name: "SQLite", licence: "public domain" },
];
