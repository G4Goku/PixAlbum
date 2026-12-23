/**
 * Gap and margin for a layout. The gap is the space between neighbouring elements: changing it
 * moves the edges they share about their midpoint. The margin is the space between the layout
 * and its page: changing it scales the layout into the page inset by the new margin, keeping
 * the gaps. Upright, visible elements take part; lines and turned elements stay put. Each page
 * of a book is its own layout, unless an element crosses the fold.
 */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { type Box, boxCenter, elementBox, isLine, placed, rotationOf, union } from "./geometry";
import { MIN_SIZE } from "./transform";

export interface Spacing {
  /** Null when no two elements are neighbours. */
  gap: number | null;
  margin: number;
}

/** Neighbours further apart than this are not a gap. */
const MAX_GAP = 40;
/** Neighbours must face each other along at least this share of the shorter side. */
const MIN_FACING = 0.25;

interface Item {
  e: Element;
  b: Box;
}

interface Pair {
  a: number;
  b: number;
  axis: "x" | "y";
}

function takesPart(e: Element): boolean {
  return !e.hidden && !isLine(e) && Math.abs(rotationOf(e)) % 360 < 1e-6;
}

/** Elements per page, or all together when one crosses from its page into another. */
function layouts(items: readonly Item[], pages: readonly Box[]): { page: Box; items: Item[] }[] {
  const out = pages.map((page) => ({ page, items: [] as Item[] }));
  let spills = false;
  for (const item of items) {
    const c = boxCenter(item.b);
    const i = Math.max(
      0,
      pages.findIndex((p) => c.x >= p.l && c.x <= p.r),
    );
    const page = pages[i] as Box;
    if (item.b.l < page.l - 1 || item.b.r > page.r + 1) spills = true;
    out[i]?.items.push(item);
  }
  if (spills) {
    const page = union(pages) as Box;
    return [{ page, items: [...items] }];
  }
  return out.filter((l) => l.items.length > 0);
}

/** Each element with its nearest facing neighbour to the right and below. */
function pairs(items: readonly Item[]): Pair[] {
  const out: Pair[] = [];
  const facing = (a0: number, a1: number, b0: number, b1: number) =>
    Math.min(a1, b1) - Math.max(a0, b0) > MIN_FACING * Math.min(a1 - a0, b1 - b0);
  items.forEach((A, a) => {
    for (const axis of ["x", "y"] as const) {
      let best: { b: number; gap: number } | null = null;
      items.forEach((B, b) => {
        if (a === b) return;
        const gap = axis === "x" ? B.b.l - A.b.r : B.b.t - A.b.b;
        const faces =
          axis === "x" ? facing(A.b.t, A.b.b, B.b.t, B.b.b) : facing(A.b.l, A.b.r, B.b.l, B.b.r);
        if (faces && gap >= -1e-6 && gap <= MAX_GAP && (!best || gap < best.gap)) best = { b, gap };
      });
      if (best) out.push({ a, b: (best as { b: number }).b, axis });
    }
  });
  return out;
}

const round = (v: number) => Math.round(v * 10) / 10;

/** The layout's current gap (the most common one) and margin (the smallest). */
export function measure(elements: readonly Element[], pages: readonly Box[]): Spacing | null {
  const items = elements.filter(takesPart).map((e) => ({ e, b: elementBox(e) }));
  if (items.length === 0) return null;
  const gaps: number[] = [];
  let margin = Number.POSITIVE_INFINITY;
  for (const { page, items: group } of layouts(items, pages)) {
    for (const p of pairs(group)) {
      const A = (group[p.a] as Item).b;
      const B = (group[p.b] as Item).b;
      gaps.push(p.axis === "x" ? B.l - A.r : B.t - A.b);
    }
    const c = union(group.map((i) => i.b)) as Box;
    margin = Math.min(margin, c.l - page.l, c.t - page.t, page.r - c.r, page.b - c.b);
  }
  gaps.sort((a, b) => a - b);
  const gap = gaps.length > 0 ? round(gaps[Math.floor(gaps.length / 2)] as number) : null;
  return { gap, margin: round(Math.max(0, margin)) };
}

/** The elements laid out again with new spacing; `from` is what `measure` gave. */
export function reflow(
  elements: readonly Element[],
  pages: readonly Box[],
  from: Spacing,
  to: Spacing,
): Element[] {
  const items = elements.filter(takesPart).map((e) => ({ e, b: elementBox(e) }));
  const placedBy = new Map<number, Element>();
  for (const { items: group } of layouts(items, pages)) {
    // Margin: scale the layout into its box grown or shrunk on every side.
    const c = union(group.map((i) => i.b)) as Box;
    const d = from.margin - to.margin;
    const next = { l: c.l - d, t: c.t - d, r: c.r + d, b: c.b + d };
    const fits = next.r - next.l > MIN_SIZE && next.b - next.t > MIN_SIZE;
    const sx = fits && c.r > c.l ? (next.r - next.l) / (c.r - c.l) : 1;
    const sy = fits && c.b > c.t ? (next.b - next.t) / (c.b - c.t) : 1;
    const [ox, oy] = fits ? [next.l, next.t] : [c.l, c.t];
    const boxes = group.map(({ b }) => ({
      l: ox + (b.l - c.l) * sx,
      r: ox + (b.r - c.l) * sx,
      t: oy + (b.t - c.t) * sy,
      b: oy + (b.b - c.t) * sy,
    }));
    // Gap: shared edges move about their midpoints, averaged where an edge has several.
    if (to.gap !== null) {
      const mids = new Map<string, number[]>();
      const add = (key: string, mid: number) => mids.set(key, [...(mids.get(key) ?? []), mid]);
      for (const p of pairs(group)) {
        const A = boxes[p.a] as Box;
        const B = boxes[p.b] as Box;
        if (p.axis === "x") {
          const mid = (A.r + B.l) / 2;
          add(`${p.a}:r`, mid);
          add(`${p.b}:l`, mid);
        } else {
          const mid = (A.b + B.t) / 2;
          add(`${p.a}:b`, mid);
          add(`${p.b}:t`, mid);
        }
      }
      const half = to.gap / 2;
      for (const [key, list] of mids) {
        const [i, edge] = key.split(":") as [string, "l" | "r" | "t" | "b"];
        const box = boxes[Number(i)] as Box;
        const mid = list.reduce((s, v) => s + v, 0) / list.length;
        box[edge] = edge === "l" || edge === "t" ? mid + half : mid - half;
      }
    }
    group.forEach(({ e }, i) => {
      const b = boxes[i] as Box;
      const w = Math.max(MIN_SIZE, b.r - b.l);
      const h = Math.max(MIN_SIZE, b.b - b.t);
      placedBy.set(e.id, placed(e, { x: b.l, y: b.t, w, h }));
    });
  }
  return elements.map((e) => placedBy.get(e.id) ?? e);
}
