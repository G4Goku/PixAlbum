/** How sharp each photo on a spread needs to be, so the editor loads the right image size. */

import type { Spread_Serialize as Spread } from "@pixalbum/bindings";
import { num } from "@pixalbum/renderer";

/** Long edges of the cached images the editor can load, in pixels. */
export const LEVELS = [256, 512, 1024, 2048] as const;
export type Level = (typeof LEVELS)[number];

/** The smallest cached size at least `px` long, or the largest there is. */
export function levelFor(px: number): Level {
  return LEVELS.find((level) => level >= px) ?? 2048;
}

/**
 * The long edge, in device pixels, each photo on the spread is drawn at: its frame's long side
 * times the crop zoom, with room for a photo whose shape differs from the frame (up to 3:2).
 * `scale` is device pixels per millimetre.
 */
export function photoNeeds(
  spread: Spread,
  box: { w: number; h: number; bleed: number },
  scale: number,
): Map<number, number> {
  const needs = new Map<number, number>();
  const want = (id: number, longMm: number, zoom: number) => {
    const px = longMm * Math.max(zoom, 1) * 1.5 * scale;
    needs.set(id, Math.max(needs.get(id) ?? 0, px));
  };
  const bg = spread.background;
  if (bg.kind === "image") {
    want(bg.photo.id, Math.max(box.w, box.h) + 2 * box.bleed, num(bg.crop.zoom, 1));
  }
  for (const e of spread.elements) {
    if (e.kind !== "photo" || !e.photo || e.hidden) continue;
    want(e.photo.id, Math.max(num(e.rect.w), num(e.rect.h)), num(e.crop.zoom, 1));
  }
  return needs;
}
