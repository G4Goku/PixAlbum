/**
 * Plane geometry for the editor, in millimetres from the trim box's top-left (y down).
 * Rotations are degrees, clockwise on screen, about an element's centre, as the renderer draws.
 */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { num } from "@pixalbum/renderer";

/** A rectangle in millimetres (the bindings' `Rect` allows null, from Rust's `f64`). */
export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Pt {
  x: number;
  y: number;
}

/** An axis-aligned box by its edges. */
export interface Box {
  l: number;
  t: number;
  r: number;
  b: number;
}

export function center(r: Rect): Pt {
  return { x: r.x + r.w / 2, y: r.y + r.h / 2 };
}

/** `p` turned `deg` clockwise about `c`. */
export function rotateAbout(p: Pt, c: Pt, deg: number): Pt {
  if (deg === 0) return p;
  const a = (deg * Math.PI) / 180;
  const cos = Math.cos(a);
  const sin = Math.sin(a);
  const dx = p.x - c.x;
  const dy = p.y - c.y;
  return { x: c.x + dx * cos - dy * sin, y: c.y + dx * sin + dy * cos };
}

/** Top-left, top-right, bottom-right and bottom-left corners as drawn. */
export function corners(r: Rect, rotation: number): [Pt, Pt, Pt, Pt] {
  const c = center(r);
  const at = (x: number, y: number) => rotateAbout({ x, y }, c, rotation);
  return [at(r.x, r.y), at(r.x + r.w, r.y), at(r.x + r.w, r.y + r.h), at(r.x, r.y + r.h)];
}

export function boxOf(points: readonly Pt[]): Box {
  let l = Number.POSITIVE_INFINITY;
  let t = Number.POSITIVE_INFINITY;
  let r = Number.NEGATIVE_INFINITY;
  let b = Number.NEGATIVE_INFINITY;
  for (const p of points) {
    l = Math.min(l, p.x);
    t = Math.min(t, p.y);
    r = Math.max(r, p.x);
    b = Math.max(b, p.y);
  }
  return { l, t, r, b };
}

/** The axis-aligned box around a rotated rectangle. */
export function bounds(r: Rect, rotation: number): Box {
  return boxOf(corners(r, rotation));
}

export function union(boxes: readonly Box[]): Box | null {
  if (boxes.length === 0) return null;
  return {
    l: Math.min(...boxes.map((b) => b.l)),
    t: Math.min(...boxes.map((b) => b.t)),
    r: Math.max(...boxes.map((b) => b.r)),
    b: Math.max(...boxes.map((b) => b.b)),
  };
}

export function intersects(a: Box, b: Box): boolean {
  return a.l <= b.r && b.l <= a.r && a.t <= b.b && b.t <= a.b;
}

export function boxFrom(a: Pt, b: Pt): Box {
  return {
    l: Math.min(a.x, b.x),
    t: Math.min(a.y, b.y),
    r: Math.max(a.x, b.x),
    b: Math.max(a.y, b.y),
  };
}

export function boxRect(b: Box): Rect {
  return { x: b.l, y: b.t, w: b.r - b.l, h: b.b - b.t };
}

export function boxCenter(b: Box): Pt {
  return { x: (b.l + b.r) / 2, y: (b.t + b.b) / 2 };
}

/** `p` in the element's own frame: from its centre, with its rotation undone. */
export function toLocal(p: Pt, r: Rect, rotation: number): Pt {
  const c = center(r);
  const q = rotateAbout(p, c, -rotation);
  return { x: q.x - c.x, y: q.y - c.y };
}

/** A line shape runs from the middle of its left edge to the middle of its right edge. */
export function lineEnds(r: Rect, rotation: number): [Pt, Pt] {
  const c = center(r);
  const y = r.y + r.h / 2;
  return [rotateAbout({ x: r.x, y }, c, rotation), rotateAbout({ x: r.x + r.w, y }, c, rotation)];
}

export function distToSegment(p: Pt, a: Pt, b: Pt): number {
  const dx = b.x - a.x;
  const dy = b.y - a.y;
  const len2 = dx * dx + dy * dy;
  const t = len2 === 0 ? 0 : Math.max(0, Math.min(1, ((p.x - a.x) * dx + (p.y - a.y) * dy) / len2));
  return Math.hypot(p.x - (a.x + t * dx), p.y - (a.y + t * dy));
}

/** An angle in (-180, 180]. */
export function normDeg(deg: number): number {
  let d = deg % 360;
  if (d > 180) d -= 360;
  if (d <= -180) d += 360;
  return Object.is(d, -0) ? 0 : d;
}

/** The element's rectangle as plain numbers. */
export function rectOf(e: Element): Rect {
  return { x: num(e.rect.x), y: num(e.rect.y), w: num(e.rect.w), h: num(e.rect.h) };
}

export function isLine(e: Element): boolean {
  return e.kind === "shape" && e.shape === "line";
}

export function rotationOf(e: Element): number {
  return num(e.rotation);
}

/** The box an element covers on the page (a line's stroke included). */
export function elementBox(e: Element): Box {
  const rotation = rotationOf(e);
  if (e.kind === "shape" && e.shape === "line") {
    const half = num(e.stroke?.widthMm) / 2;
    const [a, b] = lineEnds(rectOf(e), rotation);
    const box = boxOf([a, b]);
    return { l: box.l - half, t: box.t - half, r: box.r + half, b: box.b + half };
  }
  return bounds(rectOf(e), rotation);
}

/** A copy of the element at another place, size or angle. */
export function placed(e: Element, rect: Rect, rotation = rotationOf(e)): Element {
  return { ...e, rect, rotation } as Element;
}
