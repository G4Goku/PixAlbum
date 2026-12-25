/**
 * The built-in looks in the editor. Vite bundles `assets/looks/*.cube`; each is read once, when
 * a photo first needs it, and made into a LUT image per CanvasKit (one for the canvas and the
 * strip), as `fonts.ts` does for fonts.
 */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { activeLook, type LookImage, lutImage, parseCube } from "@pixalbum/renderer";
import type { CanvasKit } from "canvaskit-wasm";
import index from "../../../../../assets/looks/looks.json";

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

function imagesOf(ck: CanvasKit): Map<string, LookImage> {
  let images = made.get(ck);
  if (!images) {
    images = new Map();
    made.set(ck, images);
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

/** Looks of `ids` CanvasKit does not have yet (leaving out any that failed or are unknown). */
export function pendingLooks(ck: CanvasKit, ids: readonly string[]): string[] {
  const images = imagesOf(ck);
  return ids.filter((id) => !images.has(id) && !failed.has(id) && TEXTS.has(id));
}

/** Makes the LUT images of `ids`; true when any arrived (draw again). */
export async function loadLooks(ck: CanvasKit, ids: readonly string[]): Promise<boolean> {
  const images = imagesOf(ck);
  const got = await Promise.all(
    pendingLooks(ck, ids).map(async (id) => {
      try {
        const text = await TEXTS.get(id)?.();
        if (!text || images.has(id)) return false;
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
