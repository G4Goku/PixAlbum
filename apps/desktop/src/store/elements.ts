/**
 * The open spread's elements in the editor: the selection, the drawing tool, and a live preview
 * of a change under way (drag, slider, nudge) shown in place of the saved elements until it is
 * saved as one undo step.
 */

import type {
  Edit,
  Element_Serialize as Element,
  Spread_Serialize as Spread,
} from "@pixalbum/bindings";
import { create } from "zustand";
import {
  type AlignHow,
  alignBox,
  alignTo,
  distribute,
  restack,
  type Stack,
  subject,
} from "../lib/editor/align";
import { copies, type Tool } from "../lib/editor/create";
import type { Box, Rect } from "../lib/editor/geometry";
import { pickable } from "../lib/editor/hit";
import type { Line } from "../lib/editor/snap";
import { moveBy } from "../lib/editor/transform";
import { useAlbum } from "./album";
import { useEditor } from "./editor";

/** Duplicates land this far down and right, in millimetres. */
const DUPLICATE_OFFSET = 5;

export interface Draft {
  tool: Exclude<Tool, "select">;
  rect: Rect;
  rotation: number;
}

interface ElementsState {
  /** Selected element ids, back to front. */
  selection: number[];
  tool: Tool;
  /** The open spread's elements while a change is under way. */
  preview: Element[] | null;
  /** Smart guides to draw. */
  lines: Line[];
  marquee: Box | null;
  /** An element being drawn with a tool. */
  draft: Draft | null;
  hover: number | null;
  select: (ids: readonly number[]) => void;
  setTool: (tool: Tool) => void;
  setPreview: (preview: Element[] | null) => void;
  show: (parts: Partial<Pick<ElementsState, "lines" | "marquee" | "draft" | "hover">>) => void;
}

export const useElements = create<ElementsState>()((set) => ({
  selection: [],
  tool: "select",
  preview: null,
  lines: [],
  marquee: null,
  draft: null,
  hover: null,
  select: (ids) => set({ selection: [...ids] }),
  setTool: (tool) => set({ tool, hover: null }),
  setPreview: (preview) => set({ preview }),
  show: (parts) => set(parts),
}));

/** The spread open in the editor (the cover's, when the cover is open). */
export function openSpread(): Spread | null {
  const album = useAlbum.getState().view?.album;
  const id = useEditor.getState().spreadId;
  if (album?.cover && album.cover.spread.id === id) return album.cover.spread;
  return album?.spreads.find((s) => s.id === id) ?? null;
}

/** The open spread's elements as shown: with the change under way, if any. */
export function shownElements(): Element[] {
  return useElements.getState().preview ?? openSpread()?.elements ?? [];
}

export function selectedElements(): Element[] {
  const ids = new Set(useElements.getState().selection);
  return shownElements().filter((e) => ids.has(e.id));
}

async function save(edits: Edit[], label: string): Promise<void> {
  await useAlbum.getState().edit(edits, label);
}

/**
 * Saves the elements that differ from the album's as one undo step. The preview stays on
 * screen until the saved album arrives, so nothing jumps back meanwhile.
 */
export async function commitElements(next: Element[], label: string): Promise<void> {
  const spread = openSpread();
  const { setPreview } = useElements.getState();
  const before = new Map(spread?.elements.map((e) => [e.id, JSON.stringify(e)]) ?? []);
  const changed = next.filter((e) => before.get(e.id) !== JSON.stringify(e));
  if (!spread || changed.length === 0) {
    setPreview(null);
    return;
  }
  setPreview(next);
  await save([{ op: "updateElements", spread: spread.id, elements: changed }], label);
  if (useElements.getState().preview === next) setPreview(null);
}

/** Adds elements on top and selects them. */
export async function addElements(elements: Element[], label: string): Promise<void> {
  const spread = openSpread();
  if (!spread || elements.length === 0) return;
  const before = new Set(spread.elements.map((e) => e.id));
  await save([{ op: "addElements", spread: spread.id, elements }], label);
  const added = (openSpread()?.elements ?? []).filter((e) => !before.has(e.id)).map((e) => e.id);
  if (added.length > 0) useElements.getState().select(added);
}

export async function deleteSelected(): Promise<void> {
  const spread = openSpread();
  const chosen = selectedElements();
  if (!spread || chosen.length === 0) return;
  useElements.getState().select([]);
  await save(
    [{ op: "removeElements", spread: spread.id, ids: chosen.map((e) => e.id) }],
    `Deleted ${subject(chosen)}`,
  );
}

export async function duplicateSelected(): Promise<void> {
  const chosen = selectedElements();
  if (chosen.length === 0) return;
  await addElements(
    copies(chosen, DUPLICATE_OFFSET, shownElements()),
    `Duplicated ${subject(chosen)}`,
  );
}

const STACK_LABEL: Record<Stack, string> = {
  forward: "Brought %s forward",
  backward: "Sent %s backward",
  front: "Brought %s to the front",
  back: "Sent %s to the back",
};

export async function restackSelected(how: Stack): Promise<void> {
  const spread = openSpread();
  const chosen = selectedElements();
  if (!spread || chosen.length === 0) return;
  const order = spread.elements.map((e) => e.id);
  const next = restack(order, new Set(chosen.map((e) => e.id)), how);
  if (next.every((id, i) => id === order[i])) return;
  await save(
    [{ op: "arrangeElements", spread: spread.id, order: next }],
    STACK_LABEL[how].replace("%s", subject(chosen)),
  );
}

/** Saves `changed` in place of the same elements of the shown spread. */
async function commitChanged(changed: readonly Element[], label: string): Promise<void> {
  const byId = new Map(changed.map((e) => [e.id, e]));
  await commitElements(
    shownElements().map((e) => byId.get(e.id) ?? e),
    label,
  );
}

/** Lines the selection up: one element with its page, several with each other. */
export async function alignSelected(how: AlignHow, pages: readonly Box[]): Promise<void> {
  const chosen = selectedElements().filter((e) => !e.locked);
  const to = alignBox(chosen, pages);
  if (!to) return;
  await commitChanged(alignTo(chosen, how, to), `Aligned ${subject(chosen)}`);
}

/** Equal gaps between three or more selected elements. */
export async function distributeSelected(axis: "x" | "y"): Promise<void> {
  const chosen = selectedElements().filter((e) => !e.locked);
  if (chosen.length < 3) return;
  await commitChanged(distribute(chosen, axis), `Distributed ${subject(chosen)}`);
}

export function selectAll(): void {
  useElements.getState().select(
    shownElements()
      .filter(pickable)
      .map((e) => e.id),
  );
}

// Arrow-key nudges add up while keys are held and save as one step when they are let go.
let nudging: { base: Element[]; dx: number; dy: number } | null = null;

export function nudge(dx: number, dy: number): void {
  const ids = new Set(useElements.getState().selection);
  if (ids.size === 0) return;
  nudging ??= { base: shownElements(), dx: 0, dy: 0 };
  nudging.dx += dx;
  nudging.dy += dy;
  const { base, dx: x, dy: y } = nudging;
  useElements
    .getState()
    .setPreview(base.map((e) => (ids.has(e.id) && !e.locked ? moveBy(e, x, y) : e)));
}

export async function endNudge(): Promise<void> {
  const preview = useElements.getState().preview;
  if (!nudging || !preview) {
    nudging = null;
    return;
  }
  nudging = null;
  await commitElements(preview, `Moved ${subject(selectedElements())}`);
}

// A new spread starts with nothing selected; undo or redo can take selected elements away.
useEditor.subscribe((s, prev) => {
  if (s.spreadId !== prev.spreadId) {
    nudging = null;
    useElements.setState({ selection: [], preview: null, lines: [], marquee: null, draft: null });
  }
});
useAlbum.subscribe((s, prev) => {
  if (s.view === prev.view) return;
  const { selection, select } = useElements.getState();
  const ids = new Set(openSpread()?.elements.map((e) => e.id) ?? []);
  const kept = selection.filter((id) => ids.has(id));
  if (kept.length !== selection.length) select(kept);
});
