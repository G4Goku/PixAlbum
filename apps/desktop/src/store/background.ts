/**
 * The open spread's background: a change under way (slider, colour picker) is drawn in place of
 * the saved one until it is saved as one undo step.
 */

import type { Background } from "@pixalbum/bindings";
import { create } from "zustand";
import { useAlbum } from "./album";
import { useEditor } from "./editor";
import { openSpread } from "./elements";

export const useBackgroundPreview = create<{ background: Background | null }>()(() => ({
  background: null,
}));

/** The background on screen: the change under way, or the saved one. */
export function shownBackground(): Background | null {
  return useBackgroundPreview.getState().background ?? openSpread()?.background ?? null;
}

export function previewBackground(background: Background): void {
  useBackgroundPreview.setState({ background });
}

/** Saves `background` as one undo step (nothing when it is what the spread has). */
export async function setBackground(background: Background, label: string): Promise<void> {
  const spread = openSpread();
  if (!spread || JSON.stringify(spread.background) === JSON.stringify(background)) {
    useBackgroundPreview.setState({ background: null });
    return;
  }
  useBackgroundPreview.setState({ background });
  await useAlbum.getState().edit([{ op: "setBackground", spread: spread.id, background }], label);
  if (useBackgroundPreview.getState().background === background) {
    useBackgroundPreview.setState({ background: null });
  }
}

/** Saves the change on screen. */
export async function saveBackground(label: string): Promise<void> {
  const background = useBackgroundPreview.getState().background;
  if (background) await setBackground(background, label);
}

useEditor.subscribe((s, prev) => {
  if (s.spreadId !== prev.spreadId) useBackgroundPreview.setState({ background: null });
});
