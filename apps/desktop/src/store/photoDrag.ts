/**
 * Dragging a photo, from the Photos panel or out of a frame, onto the canvas. The drag follows
 * the pointer anywhere in the window; the canvas registers itself as the place photos land, and
 * drop zones (the spread background's photo well) take photos dropped on them.
 */

import { create } from "zustand";
import type { Pt } from "../lib/editor/geometry";
import { frameAt } from "../lib/editor/photos";
import { shownElements } from "./elements";
import { dropPhoto } from "./framePhotos";

export interface PhotoDrag {
  photo: number;
  /** The frame it came out of; null from the Photos panel. */
  from: number | null;
  x: number;
  y: number;
  /** The frame it would land in. */
  over: number | null;
}

export const usePhotoDrag = create<{ drag: PhotoDrag | null }>()(() => ({ drag: null }));

/** Where a point of the window is on the spread, or null off the canvas. */
export interface DropTarget {
  locate: (clientX: number, clientY: number) => { at: Pt; tol: number } | null;
}

let target: DropTarget | null = null;

/** Makes `t` the place photos land; returns the undo. */
export function setDropTarget(t: DropTarget): () => void {
  target = t;
  return () => {
    if (target === t) target = null;
  };
}

/** Where a point of the window is on the spread, or null off the canvas (ornament drops too). */
export function dropSpot(clientX: number, clientY: number): { at: Pt; tol: number } | null {
  return target?.locate(clientX, clientY) ?? null;
}

/** A place outside the canvas that takes a dropped photo. */
export interface DropZone {
  contains: (clientX: number, clientY: number) => boolean;
  drop: (photo: number) => void;
}

const zones = new Set<DropZone>();

/** Adds a drop zone; returns the undo. */
export function addDropZone(zone: DropZone): () => void {
  zones.add(zone);
  return () => zones.delete(zone);
}

/** Starts dragging `photo` from the pointer at `x`, `y`. Esc cancels. */
export function startPhotoDrag(photo: number, from: number | null, x: number, y: number): void {
  if (usePhotoDrag.getState().drag) return;
  const overAt = (cx: number, cy: number) => {
    const spot = target?.locate(cx, cy);
    return spot ? (frameAt(shownElements(), spot.at, spot.tol)?.id ?? null) : null;
  };
  usePhotoDrag.setState({ drag: { photo, from, x, y, over: overAt(x, y) } });

  const move = (e: PointerEvent) => {
    usePhotoDrag.setState({
      drag: { photo, from, x: e.clientX, y: e.clientY, over: overAt(e.clientX, e.clientY) },
    });
  };
  const stop = () => {
    window.removeEventListener("pointermove", move);
    window.removeEventListener("pointerup", up);
    window.removeEventListener("pointercancel", stop);
    window.removeEventListener("keydown", key, true);
    window.removeEventListener("blur", stop);
    usePhotoDrag.setState({ drag: null });
  };
  const up = (e: PointerEvent) => {
    const zone = [...zones].find((z) => z.contains(e.clientX, e.clientY));
    const spot = zone ? null : target?.locate(e.clientX, e.clientY);
    stop();
    if (zone) zone.drop(photo);
    else if (spot) void dropPhoto(photo, from, spot.at, spot.tol);
  };
  const key = (e: KeyboardEvent) => {
    if (e.key !== "Escape") return;
    e.preventDefault();
    e.stopPropagation();
    stop();
  };
  window.addEventListener("pointermove", move);
  window.addEventListener("pointerup", up);
  window.addEventListener("pointercancel", stop);
  window.addEventListener("keydown", key, true);
  window.addEventListener("blur", stop);
}
