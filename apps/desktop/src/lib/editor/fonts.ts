/**
 * The fonts in the editor. Vite serves the bundled files from `assets/fonts/`, the app's `pxa`
 * protocol the user's own (their file ids change with their content); each is fetched
 * once, when a text first needs it, then given to CanvasKit (one font set for the canvas and
 * the strip) and to the page as a CSS font face (text editing, the font picker).
 */

import type { Element_Serialize as Element, FontEntry } from "@pixalbum/bindings";
import {
  FONTS,
  FontSet,
  faceStyle,
  filesFor,
  fontStack,
  ownFonts,
  resolveFamily,
  type StyleKey,
  setOwnFonts,
  type TextElement,
} from "@pixalbum/renderer";
import type { CanvasKit } from "canvaskit-wasm";
import { fontUrl } from "../pxa";

const PREFIX = "assets/fonts/";

/** File (`lora/Lora-Regular.ttf`) → URL Vite serves it at. */
const URLS = new Map(
  Object.entries(
    import.meta.glob<string>("../../../../../assets/fonts/*/*.ttf", {
      query: "?url",
      import: "default",
      eager: true,
    }),
  ).map(([path, url]) => [path.slice(path.indexOf(PREFIX) + PREFIX.length), url]),
);

/** File → its family and style. */
const FACES = new Map(
  FONTS.families.flatMap((f) =>
    Object.entries(f.files).map(([key, file]) => [
      file,
      { family: f.family, key: key as StyleKey },
    ]),
  ),
);

/** The user's own file `id`'s family and style, if it is one. */
function ownFace(id: string): { family: string; key: StyleKey } | undefined {
  for (const f of ownFonts()) {
    const style = Object.entries(f.files).find(([, file]) => file === id);
    if (style) return { family: f.family, key: style[0] as StyleKey };
  }
  return undefined;
}

/** Takes the user's own fonts as the app lists them; draw again afterwards. */
export function changeOwnFonts(entries: readonly Pick<FontEntry, "family" | "files">[]): void {
  setOwnFonts(entries);
  // One that failed may have come back.
  for (const file of failed) {
    fetched.delete(file);
    faces.delete(file);
  }
  failed.clear();
}

const sets = new WeakMap<CanvasKit, FontSet>();

/** The editor's CanvasKit font set. */
export function fontSet(ck: CanvasKit): FontSet {
  let set = sets.get(ck);
  if (!set) {
    set = new FontSet(ck);
    sets.set(ck, set);
  }
  return set;
}

const fetched = new Map<string, Promise<ArrayBuffer | null>>();
const failed = new Set<string>();

function bytesOf(file: string): Promise<ArrayBuffer | null> {
  let pending = fetched.get(file);
  if (!pending) {
    const url = URLS.get(file) ?? (ownFace(file) && fontUrl(file));
    pending = (async () => {
      try {
        if (!url) throw new Error("no such font");
        const response = await fetch(url);
        if (!response.ok) throw new Error(`HTTP ${response.status}`);
        return await response.arrayBuffer();
      } catch {
        failed.add(file);
        return null;
      }
    })();
    fetched.set(file, pending);
  }
  return pending;
}

/** The font files the text boxes among `elements` need. */
export function textFiles(elements: readonly Element[]): string[] {
  const files = new Set<string>();
  for (const e of elements) if (e.kind === "text") for (const f of filesFor(e)) files.add(f);
  return [...files];
}

/** Files of `files` CanvasKit does not have yet (leaving out any that failed to load). */
export function pendingFonts(ck: CanvasKit, files: readonly string[]): string[] {
  const set = fontSet(ck);
  return files.filter((f) => !set.has(f) && !failed.has(f));
}

/** Gives CanvasKit `files`; true when any arrived (draw again). */
export async function loadFonts(ck: CanvasKit, files: readonly string[]): Promise<boolean> {
  const set = fontSet(ck);
  const got = await Promise.all(
    pendingFonts(ck, files).map(async (file) => {
      const bytes = await bytesOf(file);
      if (!bytes || set.has(file)) return false;
      set.add(file, bytes);
      return true;
    }),
  );
  return got.some(Boolean);
}

/** The CSS name of a family (prefixed, so a copy installed on the computer is never used). */
export function cssFamily(family: string): string {
  return `"PixAlbum ${family}"`;
}

/** The CSS font stack of a text box: its family, the script fallbacks, the default. */
export function cssStack(family: string): string {
  return fontStack(family).map(cssFamily).join(", ");
}

const faces = new Map<string, Promise<void>>();

/** Adds `files` to the page as CSS font faces; resolves when they can be used. */
export function loadCssFonts(files: readonly string[]): Promise<void> {
  return Promise.all(
    files.map((file) => {
      let pending = faces.get(file);
      const face = FACES.get(file) ?? ownFace(file);
      if (!pending && face) {
        pending = (async () => {
          const bytes = await bytesOf(file);
          if (!bytes) return;
          const css = new FontFace(`PixAlbum ${face.family}`, bytes.slice(0), {
            weight: face.key.startsWith("700") ? "700" : "400",
            style: face.key.endsWith("i") ? "italic" : "normal",
          });
          document.fonts.add(await css.load());
        })().catch(() => {});
        faces.set(file, pending);
      }
      return pending;
    }),
  ).then(() => {});
}

/** The CSS faces a text box needs while it is edited. */
export function cssFilesFor(t: Pick<TextElement, "text" | "font" | "weight" | "italic">): string[] {
  return filesFor({ ...t, weight: t.weight ?? 400, italic: Boolean(t.italic) });
}

/** A family's regular face, for its sample in the font picker. */
export function sampleFile(family: string): string | undefined {
  const f = resolveFamily(family);
  return f.files[faceStyle(f, 400, false).key];
}
