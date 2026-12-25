/**
 * Looks in the editor. Vite bundles the built-in `assets/looks/*.cube`; a project's own come
 * from the app's `pxa` protocol. Each is read once, when a photo first needs it, and made into
 * a LUT image per CanvasKit (one for the canvas and the strip), as `fonts.ts` does for fonts.
 */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { activeLook, type LookImage, lutImage, parseCube } from "@pixalbum/renderer";
import type { CanvasKit } from "canvaskit-wasm";
import index from "../../../../../assets/looks/looks.json";
import { lookUrl } from "../pxa";

/** A built-in look: its id and the name the panel shows. */
export interface LookInfo {
  id: string;
  name: string;
}

/** The built-in looks, in the order the panel shows them. */
export const LOOKS: readonly LookInfo[] = index;

/** Id → the file's text, loaded on first use. */
const TEXTS = new Map(
  Object.entries(
    import.meta.glob<string>("../../../../../assets/looks/*.cube", {
      query: "?raw",
      import: "default",
    }),
  ).map(([path, load]) => [path.slice(path.lastIndexOf("/") + 1, -".cube".length), load]),
);

/** The name of look `id`, or the id itself when it is not built in. */
export function lookName(id: string): string {
  return LOOKS.find((l) => l.id === id)?.name ?? id;
}

const made = new WeakMap<CanvasKit, Map<string, LookImage>>();
const failed = new Set<string>();
/** CanvasKits that have made images, so a removed look can be dropped from each. */
const kits = new Set<CanvasKit>();

/** The text of look `id`: bundled, or the open project's own. */
async function textOf(id: string): Promise<string> {
  const bundled = TEXTS.get(id);
  if (bundled) return bundled();
  const response = await fetch(lookUrl(id));
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  return response.text();
}

/** Drops look `id` (removed from the project, or another project opened under the same id). */
export function forgetLook(id: string): void {
  failed.delete(id);
  for (const ck of kits) {
    const images = made.get(ck);
    images?.get(id)?.image.delete();
    images?.delete(id);
  }
}

/** Drops every project look, for another project. */
export function forgetProjectLooks(): void {
  const ids = new Set<string>(failed);
  for (const ck of kits) for (const id of made.get(ck)?.keys() ?? []) ids.add(id);
  for (const id of ids) if (!TEXTS.has(id)) forgetLook(id);
}

function imagesOf(ck: CanvasKit): Map<string, LookImage> {
  let images = made.get(ck);
  if (!images) {
    images = new Map();
    made.set(ck, images);
    kits.add(ck);
  }
  return images;
}

/** The looks the photo frames among `elements` show. */
export function frameLooks(elements: readonly Element[]): string[] {
  const ids = new Set<string>();
  for (const e of elements) {
    const id = e.kind === "photo" ? activeLook(e.adjust) : null;
    if (id) ids.add(id);
  }
  return [...ids];
}

/** Looks of `ids` CanvasKit does not have yet (leaving out any that failed to load). */
export function pendingLooks(ck: CanvasKit, ids: readonly string[]): string[] {
  const images = imagesOf(ck);
  return ids.filter((id) => !images.has(id) && !failed.has(id));
}

/** Makes the LUT images of `ids`; true when any arrived (draw again). */
export async function loadLooks(ck: CanvasKit, ids: readonly string[]): Promise<boolean> {
  const images = imagesOf(ck);
  const got = await Promise.all(
    pendingLooks(ck, ids).map(async (id) => {
      try {
        const text = await textOf(id);
        if (images.has(id)) return false;
        const lut = parseCube(text);
        const image = lutImage(ck, lut);
        if (!image) throw new Error("no image");
        images.set(id, { image, size: lut.size });
        return true;
      } catch {
        failed.add(id);
        return false;
      }
    }),
  );
  return got.some(Boolean);
}

/** The looks CanvasKit has, for `drawSpread`'s `looks` option. */
export function lookImages(ck: CanvasKit): (id: string) => LookImage | null {
  const images = imagesOf(ck);
  return (id) => images.get(id) ?? null;
}
