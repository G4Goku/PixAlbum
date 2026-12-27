/**
 * Snapping while moving, resizing or drawing: edges and centres pull to the trim, bleed, safe
 * area, fold and page centres, and to other elements' edges and centres. The lines snapped to
 * are shown as smart guides.
 */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { type Box, elementBox, type Pt } from "./geometry";
import type { Guides } from "./guides";

/** A guide line: `axis` "x" is vertical at x = `at`, running from `from` to `to` in y. */
export interface Line {
  axis: "x" | "y";
  at: number;
  from: number;
  to: number;
}

/** Vertical lines (x) and horizontal lines (y) to snap to. */
export interface Targets {
  x: Line[];
  y: Line[];
}

/** Snap distance on screen, in CSS pixels. */
export const SNAP_PX = 6;

/** Which parts of a box snap: its start edge, middle or end edge, per axis. */
export type Part = "start" | "mid" | "end";
const ALL: readonly Part[] = ["start", "mid", "end"];

export function pageTargets(g: Guides): Targets {
  const { bleed, trim } = g;
  const xs = [bleed.x, bleed.x + bleed.w, trim.x, trim.x + trim.w, trim.x + trim.w / 2];
  const ys = [bleed.y, bleed.y + bleed.h, trim.y, trim.y + trim.h, trim.y + trim.h / 2];
  if (g.fold !== null) xs.push(g.fold / 2, g.fold + (trim.w - g.fold) / 2);
  if (g.cover) {
    const { boards, spine, joints } = g.cover;
    for (const a of [...boards, spine]) xs.push(a.x, a.x + a.w, a.x + a.w / 2);
    for (const j of joints) xs.push(j.x, j.x + j.w);
  }
  for (const s of g.safe) {
    xs.push(s.x, s.x + s.w);
    ys.push(s.y, s.y + s.h);
  }
  const unique = (v: number[]) => [...new Set(v.map((n) => Math.round(n * 1e6) / 1e6))];
  return {
    x: unique(xs).map((at) => ({ axis: "x", at, from: bleed.y, to: bleed.y + bleed.h })),
    y: unique(ys).map((at) => ({ axis: "y", at, from: bleed.x, to: bleed.x + bleed.w })),
  };
}

/** Edges and centres of the visible elements not in `skip`. */
export function elementTargets(elements: readonly Element[], skip: ReadonlySet<number>): Targets {
  const out: Targets = { x: [], y: [] };
  for (const e of elements) {
    if (e.hidden || skip.has(e.id)) continue;
    const b = elementBox(e);
    for (const at of [b.l, (b.l + b.r) / 2, b.r]) out.x.push({ axis: "x", at, from: b.t, to: b.b });
    for (const at of [b.t, (b.t + b.b) / 2, b.b]) out.y.push({ axis: "y", at, from: b.l, to: b.r });
  }
  return out;
}

export function joinTargets(a: Targets, b: Targets): Targets {
  return { x: [...a.x, ...b.x], y: [...a.y, ...b.y] };
}

/** The nearest line to any of `values` within `tol`: how far to move, and to where. */
function nearest(values: readonly number[], lines: readonly Line[], tol: number) {
  let best: { d: number; at: number } | null = null;
  for (const line of lines) {
    for (const v of values) {
      const d = line.at - v;
      if (Math.abs(d) <= tol && (!best || Math.abs(d) < Math.abs(best.d)))
        best = { d, at: line.at };
    }
  }
  return best;
}

/** The guides to show for lines at `at`, stretched to reach the snapped span. */
function shown(lines: readonly Line[], at: number, from: number, to: number): Line[] {
  const hit = lines.filter((l) => Math.abs(l.at - at) < 1e-6);
  if (hit.length === 0) return [];
  const axis = hit[0]?.axis ?? "x";
  const lo = Math.min(from, ...hit.map((l) => l.from));
  const hi = Math.max(to, ...hit.map((l) => l.to));
  return [{ axis, at, from: lo, to: hi }];
}

export interface Snapped {
  dx: number;
  dy: number;
  lines: Line[];
}

/** How far to shift `box` so its chosen parts sit on the nearest targets. */
export function snapBox(
  box: Box,
  targets: Targets,
  tol: number,
  parts: { x: readonly Part[]; y: readonly Part[] } = { x: ALL, y: ALL },
): Snapped {
  const pick = (start: number, end: number, which: readonly Part[]) =>
    which.map((p) => (p === "start" ? start : p === "end" ? end : (start + end) / 2));
  const sx = nearest(pick(box.l, box.r, parts.x), targets.x, tol);
  const sy = nearest(pick(box.t, box.b, parts.y), targets.y, tol);
  const dx = sx?.d ?? 0;
  const dy = sy?.d ?? 0;
  const lines = [
    ...(sx ? shown(targets.x, sx.at, box.t + dy, box.b + dy) : []),
    ...(sy ? shown(targets.y, sy.at, box.l + dx, box.r + dx) : []),
  ];
  return { dx, dy, lines };
}

/** A point pulled onto the nearest targets (drawing a new element, moving a line's end). */
export function snapPoint(p: Pt, targets: Targets, tol: number): { p: Pt; lines: Line[] } {
  const s = snapBox({ l: p.x, t: p.y, r: p.x, b: p.y }, targets, tol, {
    x: ["start"],
    y: ["start"],
  });
  return { p: { x: p.x + s.dx, y: p.y + s.dy }, lines: s.lines };
}
