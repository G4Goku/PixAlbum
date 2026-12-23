/** The canvas bench's scene and the path it drags along. */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { newElement } from "./create";
import type { Box } from "./geometry";
import { isPhotoFrame, type PhotoElement, withPhoto } from "./photos";

/** Filled photo frames the bench wants on the spread (Step 5's target). */
export const BENCH_FRAMES = 30;
const COLS = 6;
const ROWS = 5;
const GAP_MM = 3;
/** How far the bench drags from the start, in mm, and how long one loop takes. */
const REACH_MM = 15;
const LOOP_MS = 2000;

/**
 * The spread's elements, plus photo frames in a 6 × 5 grid over `area` until `count` frames
 * hold a photo. The photos are taken in turn from `photos`; new ids follow the highest one.
 */
export function benchScene(
  elements: readonly Element[],
  photos: readonly number[],
  area: Box,
  count = BENCH_FRAMES,
): Element[] {
  const filled = elements.filter((e) => isPhotoFrame(e) && e.photo !== null).length;
  const missing = photos.length === 0 ? 0 : Math.max(0, count - filled);
  const w = (area.r - area.l - GAP_MM * (COLS - 1)) / COLS;
  const h = (area.b - area.t - GAP_MM * (ROWS - 1)) / ROWS;
  let id = Math.max(0, ...elements.map((e) => e.id));
  const added = Array.from({ length: missing }, (_, i) => {
    const col = i % COLS;
    const row = Math.floor(i / COLS) % ROWS;
    const rect = { x: area.l + col * (w + GAP_MM), y: area.t + row * (h + GAP_MM), w, h };
    const frame = newElement("frame", rect) as PhotoElement;
    const photo = photos[(filled + i) % photos.length] as number;
    return { ...withPhoto(frame, photo), id: ++id } as Element;
  });
  return [...elements, ...added];
}

/** Where the drag is `ms` after it starts: a figure of eight, in mm from the start. */
export function benchOffset(ms: number): { dx: number; dy: number } {
  const a = (2 * Math.PI * ms) / LOOP_MS;
  return { dx: REACH_MM * Math.sin(a), dy: (REACH_MM / 2) * Math.sin(2 * a) };
}
