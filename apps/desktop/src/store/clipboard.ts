/**
 * Copy and paste in the editor, held in memory while the app runs: elements (onto any spread of
 * any album in the project) and a look (onto the selected elements).
 */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { create } from "zustand";
import { subject } from "../lib/editor/align";
import { copies, onto, type PasteMark, pasteSteps } from "../lib/editor/create";
import { spreadGuides } from "../lib/editor/guides";
import { type Look, lookOf, withLook } from "../lib/editor/style";
import { useAlbum } from "./album";
import { openPreset } from "./editor";
import { addElements, openSpread, selectedElements } from "./elements";
import { changeSelected } from "./style";

/** Pasting again onto a spread steps each copy this far down and right, in mm. */
const PASTE_STEP = 5;

interface ClipboardState {
  elements: Element[];
  /** Where they were copied from: album id and spread id. */
  from: string | null;
  /** The last copy or paste, for stepping the next paste. */
  last: PasteMark | null;
  look: Look | null;
}

export const useClipboard = create<ClipboardState>()(() => ({
  elements: [],
  from: null,
  last: null,
  look: null,
}));

function here(): string | null {
  const album = useAlbum.getState().view?.album.id;
  const spread = openSpread()?.id;
  return album && spread !== undefined ? `${album}/${spread}` : null;
}

function take(): Element[] {
  const chosen = selectedElements();
  if (chosen.length > 0) {
    const from = here();
    useClipboard.setState({
      elements: structuredClone(chosen),
      from,
      last: from ? { at: from, steps: 0 } : null,
    });
  }
  return chosen;
}

export function copySelected(): boolean {
  const chosen = take();
  if (chosen.length > 0) useAlbum.getState().say(`Copied ${subject(chosen)}`);
  return chosen.length > 0;
}

export async function cutSelected(): Promise<void> {
  const spread = openSpread();
  const chosen = take();
  if (!spread || chosen.length === 0) return;
  await useAlbum
    .getState()
    .edit(
      [{ op: "removeElements", spread: spread.id, ids: chosen.map((e) => e.id) }],
      `Cut ${subject(chosen)}`,
    );
}

/**
 * Pastes the copied elements on top and selects them: where they were on another spread (moved
 * onto it if they would miss it), a step down and right on their own spread or when pasted again.
 */
export async function pasteElements(): Promise<void> {
  const { elements, from, last } = useClipboard.getState();
  const spread = openSpread();
  const album = useAlbum.getState().view?.album;
  const at = here();
  if (!spread || !album || !at || elements.length === 0) return;
  const steps = pasteSteps(from, last, at);
  useClipboard.setState({ last: { at, steps } });
  const { trim } = spreadGuides(openPreset() ?? album.preset);
  const placed = onto(copies(elements, PASTE_STEP * steps, spread.elements), {
    l: trim.x,
    t: trim.y,
    r: trim.x + trim.w,
    b: trim.y + trim.h,
  });
  await addElements(placed, `Pasted ${subject(elements)}`);
}

export function canPaste(): boolean {
  return useClipboard.getState().elements.length > 0;
}

/** Copies how the front-most selected element looks. */
export function copyStyle(): boolean {
  const chosen = selectedElements();
  const source = chosen[chosen.length - 1];
  if (!source) return false;
  useClipboard.setState({ look: lookOf(source) });
  useAlbum.getState().say(`Copied the style of ${subject([source])}`);
  return true;
}

/** Gives the selected, unlocked elements the copied look, as one undo step. */
export async function pasteStyle(): Promise<void> {
  const { look } = useClipboard.getState();
  const chosen = selectedElements().filter((e) => !e.locked);
  if (!look || chosen.length === 0) return;
  await changeSelected((e) => withLook(e, look), `Pasted the style onto ${subject(chosen)}`);
}
