/**
 * Layout suggestions: what the suggestions for a spread depend on, which cards a page shows, and
 * where a card draws its frames and photos.
 */

import type {
  Element_Serialize as Element,
  LayoutItem_Serialize as LayoutItem,
  Preset_Serialize as Preset,
} from "@pixalbum/bindings";
import { MM_PER_PT } from "@pixalbum/renderer";
import { cssStack } from "./editor/fonts";
import { spreadGuides } from "./editor/guides";
import { isPhotoFrame } from "./editor/photos";

/** Cards shown at once; Shuffle shows the next ones. */
export const PAGE_SIZE = 8;
/** The most empty frames to lay out on a spread with no photo frames (as `MAX_BLANK`). */
export const MAX_BLANK = 12;
export const DEFAULT_BLANK = 4;

/** Which layouts the tab lists: suggestions for the photos, or designs of finished albums. */
export type LayoutList = "suggested" | "designs";

/** The unlocked photo frames a layout replaces, as the server picks them. */
export function layoutFrames(elements: readonly Element[]) {
  return elements.filter(isPhotoFrame).filter((e) => !e.locked);
}

/**
 * What a spread's suggestions depend on: its unlocked photo frames in stacking order and the
 * photos in them, or the number of empty frames asked for when it has none.
 */
export function suggestionKey(elements: readonly Element[], count: number): string {
  const frames = layoutFrames(elements);
  if (frames.length === 0) return `blank:${count}`;
  return frames.map((e) => `${e.id}:${e.photo?.id ?? "-"}`).join(",");
}

/**
 * What the list showing depends on. Designs follow only which photos are on the spread, so the
 * list stays where it is while one design after another is tried.
 */
export function listKey(
  list: LayoutList,
  elements: readonly Element[],
  count: number,
  look = true,
): string {
  if (list === "suggested") return suggestionKey(elements, count);
  const photos = layoutFrames(elements).flatMap((e) => (e.photo ? [e.photo.id] : []));
  return `${look ? "designs" : "places"}:${photos.sort((a, b) => a - b).join(",")}`;
}

/** The cards on `page`, which wraps round; Shuffle steps it. */
export function pageOf<T>(items: readonly T[], page: number): T[] {
  if (items.length <= PAGE_SIZE) return [...items];
  const pages = Math.ceil(items.length / PAGE_SIZE);
  const start = (((page % pages) + pages) % pages) * PAGE_SIZE;
  return items.slice(start, start + PAGE_SIZE);
}

/** A box as percentages of its parent, for absolute positioning. */
export interface Percent {
  left: number;
  top: number;
  width: number;
  height: number;
}

export interface CardFrame {
  box: Percent;
  photo: number | null;
  /** Where the photo lands, as percentages of the frame. */
  image: Percent;
  /** An album design's look; null for a plain photo. */
  shown: FrameShown | null;
}

export interface FrameShown {
  opacity: number;
  mono: boolean;
  /** The white edge and the corner radius, as percentages of the card's height. */
  edge: number;
  radius: number;
  /** CSS for the fade and the shape. */
  mask?: string;
  clip?: string;
}

/** A design's block, line box or words. */
export interface CardDecor {
  /** How many frames lie under it. */
  over: number;
  box: Percent;
  fill?: string;
  opacity: number;
  radius: number;
  line?: { width: number; color: string };
  words?: { text: string; font: string; size: number; color: string; align: string; turn: number };
}

export interface Card {
  /** Width over height of the trimmed spread. */
  aspect: number;
  /** The fold, as a percentage from the left; null for single pages. */
  fold: number | null;
  frames: CardFrame[];
  /** The page colour an album design sets. */
  page: string | null;
  decor: CardDecor[];
}

const pct = (v: number | null, of: number) => ((v ?? 0) / of) * 100;

/** Cards side by side: wide spreads (wider than 2:1) get a column to themselves. */
export function cardColumns(preset: Preset): 1 | 2 {
  const { trim } = spreadGuides(preset);
  return trim.w / trim.h > 2 ? 1 : 2;
}

const FADE_TO = { left: "to right", right: "to left", top: "to bottom", bottom: "to top" };

function shownOf(shown: LayoutItem["frames"][number]["shown"], height: number): FrameShown | null {
  if (!shown) return null;
  const fade = shown.mask?.fade;
  const size = (fade?.size ?? 0) * 100;
  const shape = shown.mask?.shape ?? "rect";
  return {
    opacity: shown.opacity ?? 1,
    mono: shown.mono,
    edge: pct(shown.edgeMm, height),
    radius: pct(shown.radiusMm, height),
    ...(fade && fade.edge !== "edges"
      ? { mask: `linear-gradient(${FADE_TO[fade.edge]}, transparent, black ${size}%)` }
      : {}),
    ...(shape === "circle" ? { clip: "circle(closest-side)" } : {}),
    ...(shape === "oval" ? { clip: "ellipse(closest-side closest-side)" } : {}),
  };
}

function decorOf(
  { over, element: e }: LayoutItem["decor"][number],
  box: Percent,
  height: number,
): CardDecor {
  const base = { over, box, opacity: e.opacity ?? 1, radius: 0 };
  if (e.kind === "text") {
    return {
      ...base,
      words: {
        text: e.text,
        font: cssStack(e.font),
        size: pct((e.sizePt ?? 0) * MM_PER_PT, height),
        color: e.color,
        align: e.align,
        turn: e.rotation ?? 0,
      },
    };
  }
  if (e.kind === "photo") return base;
  const { fill, stroke } = e;
  return {
    ...base,
    radius: pct(e.radiusMm, height),
    ...(fill ? { fill } : {}),
    ...(stroke ? { line: { width: pct(stroke.widthMm, height), color: stroke.color } } : {}),
  };
}

/** Where a suggestion's frames sit on the trimmed spread, and its photos in them. */
export function cardOf(item: LayoutItem, preset: Preset): Card {
  const { trim, fold } = spreadGuides(preset);
  const boxOf = (r: LayoutItem["frames"][number]["rect"]): Percent => ({
    left: pct(r.x, trim.w),
    top: pct(r.y, trim.h),
    width: pct(r.w, trim.w),
    height: pct(r.h, trim.h),
  });
  return {
    aspect: trim.w / trim.h,
    fold: fold === null ? null : pct(fold, trim.w),
    frames: item.frames.map((f) => ({
      box: boxOf(f.rect),
      photo: f.photo,
      image: {
        left: pct(f.image[0], 1),
        top: pct(f.image[1], 1),
        width: pct(f.image[2], 1),
        height: pct(f.image[3], 1),
      },
      shown: shownOf(f.shown, trim.h),
    })),
    page: item.page?.kind === "color" ? item.page.color : null,
    decor: item.decor.map((d) => decorOf(d, boxOf(d.element.rect), trim.h)),
  };
}

/** The card's words: what costs the layout most, or that it fits. */
export function cardText(item: LayoutItem): string {
  if (!item.reason) return "Fits well";
  return item.reason.charAt(0).toUpperCase() + item.reason.slice(1);
}

/** A design's words: "5 photos", or "3 of 8 empty" when the spread has fewer photos. */
export function designText(item: LayoutItem): string {
  const n = item.frames.length;
  const empty = item.frames.filter((f) => f.photo === null).length;
  if (empty === 0 || empty === n) return n === 1 ? "1 photo" : `${n} photos`;
  return `${empty} of ${n} empty`;
}

/** "4 photos", "1 photo", "3 empty frames". */
export function frameCount(frames: readonly Element[]): string {
  const filled = frames.filter((e) => isPhotoFrame(e) && e.photo !== null).length;
  const n = frames.length;
  if (filled === n) return n === 1 ? "1 photo" : `${n} photos`;
  if (filled === 0) return n === 1 ? "1 empty frame" : `${n} empty frames`;
  return `${n} frames, ${filled} with photos`;
}
