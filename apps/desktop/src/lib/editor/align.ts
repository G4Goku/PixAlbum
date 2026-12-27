/** Align, distribute and stacking order for selected elements. */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { type Box, boxCenter, elementBox, union } from "./geometry";
import type { Guides } from "./guides";
import { moveBy } from "./transform";

export type AlignHow = "left" | "center" | "right" | "top" | "middle" | "bottom";
export type Stack = "forward" | "backward" | "front" | "back";

/** Each page's trim box (one for a flat sheet, two for a book's facing pages). */
export function pageBoxes(g: Guides): Box[] {
  const { trim } = g;
  if (g.cover) {
    // Back, spine, front: what "its page" means on a cover.
    const [back, front] = g.cover.boards;
    return [back, g.cover.spine, front].map((a) => ({
      l: a.x,
      t: a.y,
      r: a.x + a.w,
      b: a.y + a.h,
    }));
  }
  if (g.fold === null) return [{ l: trim.x, t: trim.y, r: trim.x + trim.w, b: trim.y + trim.h }];
  return [
    { l: trim.x, t: trim.y, r: g.fold, b: trim.y + trim.h },
    { l: g.fold, t: trim.y, r: trim.x + trim.w, b: trim.y + trim.h },
  ];
}

/** What to align to: the page under one element, or the box around several. */
export function alignBox(elements: readonly Element[], pages: readonly Box[]): Box | null {
  const boxes = elements.map(elementBox);
  if (boxes.length !== 1) return union(boxes);
  const c = boxCenter(boxes[0] as Box);
  return pages.find((p) => c.x >= p.l && c.x <= p.r) ?? pages[0] ?? null;
}

/** Elements moved so their edges or centres line up with `to`'s. */
export function alignTo(elements: readonly Element[], how: AlignHow, to: Box): Element[] {
  return elements.map((e) => {
    const b = elementBox(e);
    switch (how) {
      case "left":
        return moveBy(e, to.l - b.l, 0);
      case "right":
        return moveBy(e, to.r - b.r, 0);
      case "center":
        return moveBy(e, (to.l + to.r - b.l - b.r) / 2, 0);
      case "top":
        return moveBy(e, 0, to.t - b.t);
      case "bottom":
        return moveBy(e, 0, to.b - b.b);
      default: // "middle"
        return moveBy(e, 0, (to.t + to.b - b.t - b.b) / 2);
    }
  });
}

/** Equal gaps between elements along an axis; the outermost two stay where they are. */
export function distribute(elements: readonly Element[], axis: "x" | "y"): Element[] {
  if (elements.length < 3) return [...elements];
  const lo = (b: Box) => (axis === "x" ? b.l : b.t);
  const hi = (b: Box) => (axis === "x" ? b.r : b.b);
  const items = elements.map((e) => ({ e, b: elementBox(e) }));
  const sorted = [...items].sort((a, b) => lo(a.b) - lo(b.b) || hi(a.b) - hi(b.b));
  const first = sorted[0] as (typeof items)[number];
  const end = Math.max(...items.map((i) => hi(i.b)));
  const sizes = items.reduce((sum, i) => sum + hi(i.b) - lo(i.b), 0);
  const gap = (end - lo(first.b) - sizes) / (items.length - 1);
  const moved = new Map<number, Element>();
  let at = lo(first.b);
  for (const { e, b } of sorted) {
    const d = at - lo(b);
    moved.set(e.id, axis === "x" ? moveBy(e, d, 0) : moveBy(e, 0, d));
    at += hi(b) - lo(b) + gap;
  }
  return elements.map((e) => moved.get(e.id) ?? e);
}

/** A new stacking order (back to front) with the chosen elements moved one step or all the way. */
export function restack(order: readonly number[], ids: ReadonlySet<number>, how: Stack): number[] {
  const chosen = order.filter((id) => ids.has(id));
  const rest = order.filter((id) => !ids.has(id));
  if (how === "front") return [...rest, ...chosen];
  if (how === "back") return [...chosen, ...rest];
  const out = [...order];
  if (how === "forward") {
    for (let i = out.length - 2; i >= 0; i--) {
      const a = out[i] as number;
      const b = out[i + 1] as number;
      if (ids.has(a) && !ids.has(b)) [out[i], out[i + 1]] = [b, a];
    }
  } else {
    for (let i = 1; i < out.length; i++) {
      const a = out[i] as number;
      const b = out[i - 1] as number;
      if (ids.has(a) && !ids.has(b)) [out[i], out[i - 1]] = [b, a];
    }
  }
  return out;
}

/** How a change names its elements: "the photo frame", "the line", "3 elements". */
export function subject(elements: readonly Element[]): string {
  if (elements.length !== 1) return `${elements.length} elements`;
  const e = elements[0] as Element;
  if (e.kind === "photo") return "the photo frame";
  if (e.kind === "text") return "the text box";
  if (e.shape === "ornament") return "the ornament";
  return e.shape === "line" ? "the line" : e.shape === "ellipse" ? "the ellipse" : "the rectangle";
}
