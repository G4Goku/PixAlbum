/** Which element is under the pointer, and which ones a marquee catches. */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { num } from "@pixalbum/renderer";
import {
  type Box,
  distToSegment,
  elementBox,
  intersects,
  isLine,
  lineEnds,
  type Pt,
  rectOf,
  rotationOf,
  toLocal,
} from "./geometry";

/** Elements the pointer can pick: hidden and locked ones are skipped. */
export function pickable(e: Element): boolean {
  return !e.hidden && !e.locked;
}

/** Whether `p` is on the element; `tol` (mm) widens thin targets such as lines. */
export function hits(e: Element, p: Pt, tol: number): boolean {
  const rotation = rotationOf(e);
  if (isLine(e)) {
    const [a, b] = lineEnds(rectOf(e), rotation);
    const half = e.kind === "shape" ? num(e.stroke?.widthMm) / 2 : 0;
    return distToSegment(p, a, b) <= Math.max(tol, half);
  }
  const rect = rectOf(e);
  const q = toLocal(p, rect, rotation);
  const hw = rect.w / 2;
  const hh = rect.h / 2;
  if (e.kind === "shape" && e.shape === "ellipse") {
    const ax = hw + tol;
    const ay = hh + tol;
    return (q.x / ax) ** 2 + (q.y / ay) ** 2 <= 1;
  }
  return Math.abs(q.x) <= hw + tol && Math.abs(q.y) <= hh + tol;
}

/** The front-most pickable element under `p`, or null. */
export function hitElement(elements: readonly Element[], p: Pt, tol: number): Element | null {
  for (let i = elements.length - 1; i >= 0; i--) {
    const e = elements[i] as Element;
    if (pickable(e) && hits(e, p, tol)) return e;
  }
  return null;
}

/** Ids of pickable elements touching the marquee, back to front. */
export function marqueeIds(elements: readonly Element[], box: Box): number[] {
  return elements.filter((e) => pickable(e) && intersects(elementBox(e), box)).map((e) => e.id);
}

/** The ids with every member of their groups added, in stacking order. */
export function withGroups(elements: readonly Element[], ids: readonly number[]): number[] {
  const chosen = new Set(ids);
  const groups = new Set(
    elements.filter((e) => chosen.has(e.id) && e.group !== null).map((e) => e.group),
  );
  return elements
    .filter((e) => chosen.has(e.id) || (e.group !== null && groups.has(e.group) && pickable(e)))
    .map((e) => e.id);
}
