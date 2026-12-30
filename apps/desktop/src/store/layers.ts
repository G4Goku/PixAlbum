/**
 * Layers: which list the left panel shows and which groups are open, and the changes made from
 * the layers list or its keys (group, ungroup, lock, hide, reorder), each one undo step.
 */

import type { Edit } from "@pixalbum/bindings";
import { create } from "zustand";
import { subject } from "../lib/editor/align";
import {
  grouped,
  type LayerRef,
  type LayerRow,
  moveLayers,
  type Side,
  ungrouped,
} from "../lib/editor/layers";
import { useAlbum } from "./album";
import { useEditor } from "./editor";
import { openSpread, selectedElements, useElements } from "./elements";
import { usePanels } from "./panels";

export type PanelTab = "photos" | "ornaments" | "layers";

interface LayersState {
  /** What the panel left of the canvas lists. */
  tab: PanelTab;
  /** Groups shown with their members. */
  open: ReadonlySet<number>;
  /** Shows a list, and the panel when it is hidden. */
  setTab: (tab: PanelTab) => void;
  toggleOpen: (group: number) => void;
}

export const useLayers = create<LayersState>()((set) => ({
  tab: "photos",
  open: new Set(),
  setTab: (tab) => {
    set({ tab });
    usePanels.getState().show("left");
  },
  toggleOpen: (group) =>
    set((s) => {
      const open = new Set(s.open);
      if (!open.delete(group)) open.add(group);
      return { open };
    }),
}));

useEditor.subscribe((s, prev) => {
  if (s.spreadId !== prev.spreadId) useLayers.setState({ open: new Set() });
});

async function save(edits: Edit[], label: string): Promise<void> {
  await useAlbum.getState().edit(edits, label);
}

/** Groups two or more selected elements, together in the stack where the front-most one was. */
export async function groupSelected(): Promise<void> {
  const spread = openSpread();
  const chosen = selectedElements();
  if (!spread) return;
  const made = grouped(
    spread.elements,
    chosen.map((e) => e.id),
  );
  if (!made) return;
  const ids = new Set(chosen.map((e) => e.id));
  const edits: Edit[] = [];
  if (made.order.some((id, i) => id !== spread.elements[i]?.id)) {
    edits.push({ op: "arrangeElements", spread: spread.id, order: made.order });
  }
  edits.push({
    op: "updateElements",
    spread: spread.id,
    elements: spread.elements
      .filter((e) => ids.has(e.id))
      .map((e) => ({ ...e, group: made.group })),
  });
  await save(edits, `Grouped ${subject(chosen)}`);
}

/** Takes the selected elements out of their groups. */
export async function ungroupSelected(): Promise<void> {
  const spread = openSpread();
  const chosen = selectedElements().filter((e) => e.group !== null);
  if (!spread || chosen.length === 0) return;
  const changed = ungrouped(
    spread.elements,
    chosen.map((e) => e.id),
  );
  await save(
    [{ op: "updateElements", spread: spread.id, elements: changed }],
    `Ungrouped ${subject(chosen)}`,
  );
}

type Flag = "locked" | "hidden";
const FLAG_LABEL: Record<Flag, [string, string]> = {
  locked: ["Locked", "Unlocked"],
  hidden: ["Hid", "Showed"],
};

/** Locks or hides the elements (default: the selection), or undoes that when all already are. */
export async function toggleFlag(
  flag: Flag,
  ids: readonly number[] = useElements.getState().selection,
): Promise<void> {
  const spread = openSpread();
  const wanted = new Set(ids);
  const chosen = spread?.elements.filter((e) => wanted.has(e.id)) ?? [];
  if (!spread || chosen.length === 0) return;
  const on = chosen.some((e) => !e[flag]);
  const [yes, no] = FLAG_LABEL[flag];
  await save(
    [
      {
        op: "updateElements",
        spread: spread.id,
        elements: chosen.map((e) => ({ ...e, [flag]: on })),
      },
    ],
    `${on ? yes : no} ${subject(chosen)}`,
  );
}

/** Moves a layer above or below another in the stack. */
export async function moveLayer(moving: LayerRef, target: LayerRef, side: Side): Promise<void> {
  const spread = openSpread();
  const order = spread ? moveLayers(spread.elements, moving, target, side) : null;
  if (!spread || !order) return;
  await save([{ op: "arrangeElements", spread: spread.id, order }], "Reordered the layers");
}

/** Selects a row's element or group; with `add`, adds it to the selection or takes it out. */
export function selectLayer(row: LayerRow, add: boolean): void {
  const ids = row.kind === "group" ? row.ids : [row.id];
  const els = useElements.getState();
  if (!add) {
    els.select(ids);
    return;
  }
  const now = new Set(els.selection);
  els.select(
    ids.every((id) => now.has(id))
      ? els.selection.filter((id) => !ids.includes(id))
      : [...els.selection, ...ids.filter((id) => !now.has(id))],
  );
}
