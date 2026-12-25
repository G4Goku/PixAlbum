/**
 * Photos in frames: how often each photo is used, filling, swapping and moving photos between
 * frames, and a new frame shaped like a photo. Photos are named by id; the app fills in the
 * fingerprint when the change is saved.
 */

import type { Element_Serialize as Element, Spread_Serialize as Spread } from "@pixalbum/bindings";
import { newElement } from "./create";
import type { Box, Pt } from "./geometry";
import { hitElement } from "./hit";

export type PhotoElement = Extract<Element, { kind: "photo" }>;

const FULL = { cx: 0.5, cy: 0.5, zoom: 1 };
/** A dropped photo's new frame: its long side is this share of its page's shorter side. */
const NEW_FRAME_SHARE = 0.5;

export function isPhotoFrame(e: Element): e is PhotoElement {
  return e.kind === "photo";
}

/** How many times each photo appears in the album, in frames and as backgrounds. */
export function usage(spreads: readonly Spread[]): Map<number, number> {
  const counts = new Map<number, number>();
  const add = (id: number) => counts.set(id, (counts.get(id) ?? 0) + 1);
  for (const spread of spreads) {
    if (spread.background.kind === "image") add(spread.background.photo.id);
    for (const e of spread.elements) if (isPhotoFrame(e) && e.photo) add(e.photo.id);
  }
  return counts;
}

/** The frame showing `photoId`, filled and centred. */
export function withPhoto(frame: PhotoElement, photoId: number): PhotoElement {
  return { ...frame, photo: { id: photoId, fp: "" }, crop: { ...FULL } };
}

/** An empty frame. */
export function withoutPhoto(frame: PhotoElement): PhotoElement {
  return { ...frame, photo: null, crop: { ...FULL } };
}

/** The two frames with their photos (and how each is cropped) traded. */
export function swapPhotos(a: PhotoElement, b: PhotoElement): [PhotoElement, PhotoElement] {
  return [
    { ...a, photo: b.photo, crop: b.crop },
    { ...b, photo: a.photo, crop: a.crop },
  ];
}

/** The front-most photo frame under `p` that can take a photo (not hidden or locked). */
export function frameAt(elements: readonly Element[], p: Pt, tol: number): PhotoElement | null {
  const hit = hitElement(elements.filter(isPhotoFrame), p, tol);
  return hit && isPhotoFrame(hit) ? hit : null;
}

/**
 * A new frame for a photo dropped on empty space: shaped like the photo (`aspect` = width ÷
 * height), centred on `at`, its long side half the shorter side of the page under it.
 */
export function frameFor(photoId: number, aspect: number, at: Pt, pages: readonly Box[]): Element {
  const page = pages.find((b) => at.x >= b.l && at.x <= b.r) ?? pages[0];
  const side = page ? Math.min(page.r - page.l, page.b - page.t) * NEW_FRAME_SHARE : 100;
  const a = aspect > 0 ? aspect : 1.5;
  const w = a >= 1 ? side : side * a;
  const h = a >= 1 ? side / a : side;
  const frame = newElement("frame", { x: at.x - w / 2, y: at.y - h / 2, w, h }) as PhotoElement;
  return withPhoto(frame, photoId);
}

/**
 * The tile the arrow keys move to in a grid of `count` tiles, `columns` wide, from tile `at`:
 * Left/Right by one, Up/Down by a row, Home/End to the ends; it stops at the edges. Null for
 * any other key.
 */
export function nextTile(key: string, at: number, count: number, columns: number): number | null {
  const last = count - 1;
  const step: Record<string, number> = {
    ArrowLeft: at - 1,
    ArrowRight: at + 1,
    ArrowUp: at - columns,
    ArrowDown: at + columns,
    Home: 0,
    End: last,
  };
  const to = step[key];
  if (to === undefined) return null;
  return to < 0 || to > last ? at : to;
}
