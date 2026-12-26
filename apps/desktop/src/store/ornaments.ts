/**
 * Ornaments from the left panel: a click adds one in the middle of the right page, a drag drops
 * one where it is let go. Each is one undo step.
 */

import { ornament } from "@pixalbum/renderer";
import { create } from "zustand";
import { pageBoxes } from "../lib/editor/align";
import type { Pt } from "../lib/editor/geometry";
import { spreadGuides } from "../lib/editor/guides";
import { newOrnament } from "../lib/editor/ornaments";
import { useAlbum } from "./album";
import { addElements } from "./elements";
import { dropSpot } from "./photoDrag";

/** Adds ornament `id` to the open spread, centred on `at` or in the middle of the right page. */
export async function addOrnament(id: string, at: Pt | null = null): Promise<void> {
  const o = ornament(id);
  const preset = useAlbum.getState().view?.album.preset;
  if (!o || !preset) return;
  const pages = pageBoxes(spreadGuides(preset));
  await addElements([newOrnament(o, pages, at)], `Added the ${o.name.toLowerCase()}`);
}

export interface OrnamentDrag {
  id: string;
  x: number;
  y: number;
  /** Whether letting go here lands on the spread. */
  over: boolean;
}

export const useOrnamentDrag = create<{ drag: OrnamentDrag | null }>()(() => ({ drag: null }));

/** Starts dragging ornament `id` from the pointer at `x`, `y`. Esc cancels. */
export function startOrnamentDrag(id: string, x: number, y: number): void {
  if (useOrnamentDrag.getState().drag) return;
  const set = (cx: number, cy: number) =>
    useOrnamentDrag.setState({ drag: { id, x: cx, y: cy, over: dropSpot(cx, cy) !== null } });
  set(x, y);
  const move = (e: PointerEvent) => set(e.clientX, e.clientY);
  const stop = () => {
    window.removeEventListener("pointermove", move);
    window.removeEventListener("pointerup", up);
    window.removeEventListener("pointercancel", stop);
    window.removeEventListener("keydown", key, true);
    window.removeEventListener("blur", stop);
    useOrnamentDrag.setState({ drag: null });
  };
  const up = (e: PointerEvent) => {
    const spot = dropSpot(e.clientX, e.clientY);
    stop();
    if (spot) void addOrnament(id, spot.at);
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
