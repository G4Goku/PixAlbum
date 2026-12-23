/** Moving, resizing and rotating elements, alone or together. */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import {
  type Box,
  boxOf,
  boxRect,
  center,
  isLine,
  lineEnds,
  normDeg,
  type Pt,
  placed,
  type Rect,
  rectOf,
  rotateAbout,
  rotationOf,
  toLocal,
} from "./geometry";

export type Handle = "n" | "s" | "e" | "w" | "ne" | "nw" | "se" | "sw";
export const HANDLES: readonly Handle[] = ["nw", "n", "ne", "e", "se", "s", "sw", "w"];
/** Smallest width or height a resize leaves, in millimetres. */
export const MIN_SIZE = 1;
/** Shift snaps rotation to steps of this many degrees. */
export const ROTATE_STEP = 15;

/** Which way each handle moves the edges: -1 the left/top, 1 the right/bottom. */
export const HANDLE_SIGN: Record<Handle, [number, number]> = {
  n: [0, -1],
  s: [0, 1],
  e: [1, 0],
  w: [-1, 0],
  ne: [1, -1],
  nw: [-1, -1],
  se: [1, 1],
  sw: [-1, 1],
};

export interface ResizeOptions {
  /** Keep the width-to-height ratio (Shift). */
  ratio: boolean;
  /** Grow from the centre (Alt). */
  centred: boolean;
}

/** One axis of a resize: the new near and far edge (local, from the centre). */
function span(sign: number, half: number, pointer: number, centred: boolean): [number, number] {
  if (sign === 0) return [-half, half];
  if (centred) {
    const h = Math.max(MIN_SIZE / 2, Math.abs(pointer));
    return [-h, h];
  }
  return sign > 0
    ? [-half, Math.max(-half + MIN_SIZE, pointer)]
    : [Math.min(half - MIN_SIZE, pointer), half];
}

/**
 * The rectangle after dragging `handle` to `p`. The opposite edge or corner stays where it was
 * on the page, also for a rotated element (whose rotation does not change).
 */
export function resizeRect(
  start: Rect,
  rotation: number,
  handle: Handle,
  p: Pt,
  opts: ResizeOptions,
): Rect {
  const [sx, sy] = HANDLE_SIGN[handle];
  const q = toLocal(p, start, rotation);
  let [l, r] = span(sx, start.w / 2, q.x, opts.centred);
  let [t, b] = span(sy, start.h / 2, q.y, opts.centred);
  if (opts.ratio && start.w > 0 && start.h > 0) {
    const aspect = start.w / start.h;
    let w = r - l;
    let h = b - t;
    if (sx !== 0 && sy !== 0) {
      if (w / start.w > h / start.h) h = w / aspect;
      else w = h * aspect;
    } else if (sx !== 0) h = w / aspect;
    else w = h * aspect;
    [l, r] =
      sx > 0 && !opts.centred ? [l, l + w] : sx < 0 && !opts.centred ? [r - w, r] : [-w / 2, w / 2];
    [t, b] =
      sy > 0 && !opts.centred ? [t, t + h] : sy < 0 && !opts.centred ? [b - h, b] : [-h / 2, h / 2];
  }
  const c = center(start);
  const mid = rotateAbout({ x: c.x + (l + r) / 2, y: c.y + (t + b) / 2 }, c, rotation);
  const w = r - l;
  const h = b - t;
  return { x: mid.x - w / 2, y: mid.y - h / 2, w, h };
}

/** A box after dragging one of its handles (no rotation). */
export function resizeBox(box: Box, handle: Handle, p: Pt, opts: ResizeOptions): Box {
  const r = resizeRect(boxRect(box), 0, handle, p, opts);
  return { l: r.x, t: r.y, r: r.x + r.w, b: r.y + r.h };
}

export function moveBy(e: Element, dx: number, dy: number): Element {
  const r = rectOf(e);
  return placed(e, { ...r, x: r.x + dx, y: r.y + dy });
}

/** A line shape between two points; `h` keeps the shape's height. */
export function lineBetween(a: Pt, b: Pt, h: number): { rect: Rect; rotation: number } {
  const w = Math.hypot(b.x - a.x, b.y - a.y);
  const mid = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  const rotation = w === 0 ? 0 : normDeg((Math.atan2(b.y - a.y, b.x - a.x) * 180) / Math.PI);
  return { rect: { x: mid.x - w / 2, y: mid.y - h / 2, w, h }, rotation };
}

/** Moves one end of a line (0: start, 1: end) to `p`. */
export function moveLineEnd(e: Element, end: 0 | 1, p: Pt): Element {
  const r = rectOf(e);
  const ends = lineEnds(r, rotationOf(e));
  const [a, b] = end === 0 ? [p, ends[1]] : [ends[0], p];
  const { rect, rotation } = lineBetween(a, b, r.h);
  return placed(e, rect, rotation);
}

/** Elements stretched from box `from` to box `to`, each keeping its place within it. */
export function scaleGroup(elements: readonly Element[], from: Box, to: Box): Element[] {
  const fw = from.r - from.l;
  const fh = from.b - from.t;
  const sx = fw > 0 ? (to.r - to.l) / fw : 1;
  const sy = fh > 0 ? (to.b - to.t) / fh : 1;
  const map = (p: Pt): Pt => ({ x: to.l + (p.x - from.l) * sx, y: to.t + (p.y - from.t) * sy });
  return elements.map((e) => {
    const rotation = rotationOf(e);
    const r = rectOf(e);
    if (isLine(e)) {
      const [a, b] = lineEnds(r, rotation);
      const line = lineBetween(map(a), map(b), r.h);
      return placed(e, line.rect, line.rotation);
    }
    const c = map(center(r));
    const turn = Math.abs(normDeg(rotation)) % 180;
    const [kw, kh] =
      turn < 1e-6
        ? [sx, sy]
        : Math.abs(turn - 90) < 1e-6
          ? [sy, sx]
          : [Math.sqrt(sx * sy), Math.sqrt(sx * sy)];
    const w = Math.max(MIN_SIZE, r.w * kw);
    const h = Math.max(MIN_SIZE, r.h * kh);
    return placed(e, { x: c.x - w / 2, y: c.y - h / 2, w, h });
  });
}

/** Elements turned `delta` degrees about `pivot`, each also turning itself. */
export function rotateGroup(elements: readonly Element[], pivot: Pt, delta: number): Element[] {
  return elements.map((e) => {
    const r = rectOf(e);
    const c = rotateAbout(center(r), pivot, delta);
    return placed(e, { ...r, x: c.x - r.w / 2, y: c.y - r.h / 2 }, normDeg(rotationOf(e) + delta));
  });
}

/** Degrees from `pivot` toward `p`, clockwise from the x axis. */
export function angleAt(pivot: Pt, p: Pt): number {
  return (Math.atan2(p.y - pivot.y, p.x - pivot.x) * 180) / Math.PI;
}

/** The box around elements, from their corners. */
export function groupBox(boxes: readonly Box[]): Box {
  return boxOf(
    boxes.flatMap((b) => [
      { x: b.l, y: b.t },
      { x: b.r, y: b.b },
    ]),
  );
}
