/**
 * The spread editor's own state: which spread is open, the view (zoom and pan), the canvas size
 * and whether guides show. The album itself lives in `store/album.ts`.
 */

import type { Preset_Serialize as Preset } from "@pixalbum/bindings";
import { spreadBox } from "@pixalbum/renderer";
import { useMemo } from "react";
import { create } from "zustand";
import { isCover, shownAlbum } from "../lib/cover";
import {
  ACTUAL_SIZE,
  fitView,
  minZoom,
  panBy,
  type View,
  zoomAt,
  zoomStop,
} from "../lib/editor/viewport";
import { useAlbum } from "./album";

interface Size {
  w: number;
  h: number;
}

interface EditorState {
  /** The spread open in the editor; null shows all spreads. */
  spreadId: number | null;
  /** Null fits the spread to the canvas (and keeps fitting as the window resizes). */
  view: View | null;
  /** The canvas area in CSS pixels. */
  size: Size;
  guides: boolean;
  openSpread: (id: number) => void;
  closeSpread: () => void;
  setView: (view: View | null) => void;
  setSize: (size: Size) => void;
  toggleGuides: () => void;
}

export const useEditor = create<EditorState>()((set) => ({
  spreadId: null,
  view: null,
  size: { w: 0, h: 0 },
  guides: true,
  openSpread: (id) => {
    // Spreads of an album share one size: moving between them keeps the zoom; the cover is
    // another size, so going to or from it fits again. Set before the selection below, so the
    // album subscriber at the end sees this spread, not the gone one.
    const album = useAlbum.getState().view?.album;
    const cover = (sid: number | null) => album !== undefined && isCover(album, sid);
    set((s) => ({
      spreadId: id,
      view: s.spreadId === null || cover(s.spreadId) || cover(id) ? null : s.view,
    }));
    // The grid's selection follows, so "All spreads" shows where the editor was.
    if (!cover(id)) useAlbum.getState().select(id, "only");
  },
  closeSpread: () => set({ spreadId: null, view: null }),
  setView: (view) => set({ view }),
  setSize: (size) =>
    set((s) => {
      const [dw, dh] = [size.w - s.size.w, size.h - s.size.h];
      if (dw === 0 && dh === 0) return s;
      // What is in the middle of the canvas stays there as panels and the window change.
      const known = s.size.w > 0 && s.size.h > 0 && size.w > 0 && size.h > 0;
      return { size, view: s.view && known ? panBy(s.view, dw / 2, dh / 2) : s.view };
    }),
  toggleGuides: () => set((s) => ({ guides: !s.guides })),
}));

/** What the open spread is drawn on: the album's preset, or the cover's sheet. */
export function openPreset(): Preset | null {
  const view = useAlbum.getState().view;
  if (!view) return null;
  return shownAlbum(view, useEditor.getState().spreadId).album.preset;
}

/** The view on screen: the one set, or the one that fits the spread. */
export function currentView(): { view: View; fit: View } | null {
  const preset = openPreset();
  const { view, size } = useEditor.getState();
  if (!preset || size.w <= 0 || size.h <= 0) return null;
  const fit = fitView(size, spreadBox(preset));
  return { view: view ?? fit, fit };
}

/** The view on screen for a spread of `preset`, kept current (a hook). */
export function useShownView(preset: Preset): { view: View; fit: View } {
  const size = useEditor((s) => s.size);
  const stored = useEditor((s) => s.view);
  const fit = useMemo(() => fitView(size, spreadBox(preset)), [size, preset]);
  return { view: stored ?? fit, fit };
}

/** Zooms to `zoom` CSS px per mm about a canvas point (default: the canvas centre). */
export function zoomTo(zoom: number, at?: { x: number; y: number }): void {
  const current = currentView();
  if (!current) return;
  const { size, setView } = useEditor.getState();
  const p = at ?? { x: size.w / 2, y: size.h / 2 };
  setView(zoomAt(current.view, zoom, p.x, p.y, minZoom(current.fit)));
}

/** To the next round zoom in (1) or out (-1). */
export function zoomStep(dir: 1 | -1): void {
  const current = currentView();
  if (current) zoomTo(zoomStop(current.view.zoom, dir));
}

/** 100 %: the spread at its printed size on a 96 dpi screen. */
export function actualSize(): void {
  zoomTo(ACTUAL_SIZE);
}

/** The open spread's position in the album, or -1. */
export function openSpreadIndex(spreadId: number | null): number {
  const album = useAlbum.getState().view?.album;
  return spreadId === null || !album ? -1 : album.spreads.findIndex((s) => s.id === spreadId);
}

/** The spreads in the editor's order: the cover first, when there is one. */
export function stepIds(): number[] {
  const album = useAlbum.getState().view?.album;
  if (!album) return [];
  const ids = album.spreads.map((s) => s.id);
  return album.cover ? [album.cover.spread.id, ...ids] : ids;
}

/** Opens the spread `delta` places from the open one (PageUp / PageDown), if there is one. */
export function stepSpread(delta: number): void {
  const { spreadId, openSpread } = useEditor.getState();
  if (spreadId === null) return;
  const ids = stepIds();
  const next = ids[ids.indexOf(spreadId) + delta];
  if (next !== undefined) openSpread(next);
}

// A different album (or none) closes the editor; a deleted spread falls back to its neighbour.
useAlbum.subscribe((s, prev) => {
  const { spreadId, closeSpread, openSpread } = useEditor.getState();
  if (spreadId === null || s.view === prev.view) return;
  if (s.view?.album.id !== prev.view?.album.id) {
    closeSpread();
    return;
  }
  const spreads = s.view?.album.spreads ?? [];
  if (spreads.some((sp) => sp.id === spreadId)) return;
  if (s.view && isCover(s.view.album, spreadId)) return;
  const before = prev.view?.album.spreads.findIndex((sp) => sp.id === spreadId) ?? -1;
  const fallback = spreads[Math.min(Math.max(before, 0), spreads.length - 1)];
  if (fallback) openSpread(fallback.id);
  else closeSpread();
});
