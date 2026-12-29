/**
 * Editing a text box in place: a text field over the canvas holds the words while the canvas
 * leaves that box out. A new box joins the spread only once it has text. Finishing saves one
 * undo step and grows the box to fit its text.
 */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { filesFor, type TextElement, textHeight } from "@pixalbum/renderer";
import { create } from "zustand";
import { loadCanvasKit } from "../lib/canvaskit";
import { fontSet, loadFonts } from "../lib/editor/fonts";
import { useAlbum } from "./album";
import { useEditor } from "./editor";
import { addElements, commitElements, openSpread, selectedElements, useElements } from "./elements";

interface TextEditState {
  /** The box being edited, as it was when editing started. */
  element: TextElement | null;
  /** Not on the spread yet: made with the text tool. */
  isNew: boolean;
  draft: string;
}

export const useTextEdit = create<TextEditState>()(() => ({
  element: null,
  isNew: false,
  draft: "",
}));

/** The one selected element, when it is a text box. */
export function selectedText(): TextElement | null {
  const chosen = selectedElements();
  const only = chosen.length === 1 ? chosen[0] : undefined;
  return only?.kind === "text" ? only : null;
}

export function startTextEdit(element: TextElement): void {
  const isNew = element.id === 0;
  if (!isNew) useElements.getState().select([element.id]);
  else useElements.getState().select([]);
  useTextEdit.setState({ element, isNew, draft: element.text });
}

export function setTextDraft(draft: string): void {
  useTextEdit.setState({ draft });
}

/** Leaves editing without saving. */
export function cancelTextEdit(): void {
  useTextEdit.setState({ element: null, isNew: false, draft: "" });
}

/** `t` made at least as tall as its text needs (exactly as tall, for a new box). */
export async function fitted(t: TextElement, exact = false): Promise<TextElement> {
  if (!t.text) return t;
  const ck = await loadCanvasKit();
  await loadFonts(ck, filesFor(t));
  const need = textHeight(ck, fontSet(ck), t);
  const h = t.rect.h ?? 0;
  return need > 0 && (exact || need > h) ? { ...t, rect: { ...t.rect, h: need } } : t;
}

/**
 * Text boxes after a resize: one whose width changed is fitted to its text exactly (its lines
 * changed, so a box left too tall would cover what is under it); others at least to their text.
 */
export async function fitResized(
  next: readonly Element[],
  base: readonly Element[],
): Promise<Element[]> {
  const before = new Map(base.map((e) => [e.id, e]));
  return Promise.all(
    next.map((e) => {
      const was = before.get(e.id);
      if (e.kind !== "text" || !was || was === e) return e;
      return fitted(e, Math.abs((e.rect.w ?? 0) - (was.rect.w ?? 0)) > 1e-6);
    }),
  );
}

/** Saves the text and leaves editing. Clearing a box's text deletes the box. */
export async function finishTextEdit(): Promise<void> {
  const { element, isNew, draft } = useTextEdit.getState();
  if (!element) return;
  cancelTextEdit();
  const text = draft.replace(/\s+$/, "");
  if (isNew) {
    if (text.trim())
      await addElements([await fitted({ ...element, text }, true)], "Added a text box");
    return;
  }
  const spread = openSpread();
  const saved = spread?.elements.find((e) => e.id === element.id);
  if (!spread || saved?.kind !== "text" || saved.text === text) return;
  if (!text.trim()) {
    useElements.getState().select([]);
    await useAlbum
      .getState()
      .edit([{ op: "removeElements", spread: spread.id, ids: [saved.id] }], "Deleted the text box");
    return;
  }
  // Words typed over a design's sample are the user's own, and print.
  const next = await fitted({ ...saved, text, sample: false });
  await commitElements(
    spread.elements.map((e) => (e.id === next.id ? next : e)),
    "Edited the text",
  );
}

// Editing ends when another spread opens or the box goes away (undo, delete).
useEditor.subscribe((s, prev) => {
  if (s.spreadId !== prev.spreadId && useTextEdit.getState().element) cancelTextEdit();
});
useAlbum.subscribe(() => {
  const { element, isNew } = useTextEdit.getState();
  if (element && !isNew && !openSpread()?.elements.some((e) => e.id === element.id)) {
    cancelTextEdit();
  }
});
