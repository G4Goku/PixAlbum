/**
 * Layouts: which panel shows right of the canvas, the suggested layouts for the open spread,
 * and applying, saving and removing layouts. Applying is one undo step.
 */

import { commands, type LayoutItem_Serialize as LayoutItem } from "@pixalbum/bindings";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { DEFAULT_BLANK, type LayoutList, layoutFrames, MAX_BLANK } from "../lib/layouts";
import { useAlbum } from "./album";
import { useEditor } from "./editor";
import { openSpread } from "./elements";
import { usePanels } from "./panels";

export type RightTab = "arrange" | "layouts" | "comments";

interface LayoutsState {
  tab: RightTab;
  list: LayoutList;
  /** Album designs come with their colours, effects and word places, not only photo places. */
  look: boolean;
  /** The spread and key the suggestions are for; see `listKey`. */
  spread: number | null;
  key: string | null;
  items: LayoutItem[] | null;
  error: string | null;
  /** Which eight cards show; Shuffle steps it. */
  page: number;
  /** Empty frames to lay out on a spread with no photo frames. */
  count: number;
  /** A layout is being applied, saved or removed. */
  busy: boolean;
  /** Shows a tab, and the panel when it is hidden. */
  setTab: (tab: RightTab) => void;
  setList: (list: LayoutList) => void;
  setLook: (look: boolean) => void;
  setCount: (count: number) => void;
  shuffle: () => void;
}

const LOOK_KEY = "pixalbum.designLook";

export const useLayouts = create<LayoutsState>()((set) => ({
  tab: "arrange",
  list: "suggested",
  look: localStorage.getItem(LOOK_KEY) !== "off",
  spread: null,
  key: null,
  items: null,
  error: null,
  page: 0,
  count: DEFAULT_BLANK,
  busy: false,
  setTab: (tab) => {
    set({ tab });
    usePanels.getState().show("right");
  },
  setList: (list) => set({ list }),
  setLook: (look) => {
    localStorage.setItem(LOOK_KEY, look ? "on" : "off");
    set({ look });
  },
  setCount: (count) => set({ count: Math.min(Math.max(Math.round(count), 1), MAX_BLANK) }),
  shuffle: () => set((s) => ({ page: s.page + 1 })),
}));

useEditor.subscribe((s, prev) => {
  if (s.spreadId !== prev.spreadId) useLayouts.setState({ page: 0 });
});

/** The count to send: only a spread with no photo frames lays out empty ones. */
function blankCount(): number | null {
  const spread = openSpread();
  if (!spread || layoutFrames(spread.elements).length > 0) return null;
  return useLayouts.getState().count;
}

let asked = 0;

/** Fetches the list showing for `spread` unless those for `key` are already there. */
export async function loadLayouts(spread: number, key: string, force = false): Promise<void> {
  const s = useLayouts.getState();
  if (!inApp || (!force && s.spread === spread && s.key === key)) return;
  const ask = ++asked;
  const fresh = s.spread !== spread || s.key !== key;
  useLayouts.setState({ spread, key, error: null, ...(fresh ? { items: null, page: 0 } : {}) });
  try {
    const got = await (s.list === "designs"
      ? commands.layoutDesigns(spread, s.look)
      : commands.layoutSuggest(spread, blankCount()));
    if (ask === asked) useLayouts.setState({ items: got.items });
  } catch (err) {
    if (ask === asked) useLayouts.setState({ items: [], error: errorMessage(err) });
  }
}

async function busy(work: () => Promise<void>): Promise<void> {
  if (useLayouts.getState().busy) return;
  useLayouts.setState({ busy: true });
  try {
    await work();
  } finally {
    useLayouts.setState({ busy: false });
  }
}

/** Lays the open spread out with `layout` (or an album design), as one step to undo. */
export async function applyLayout(layout: string): Promise<void> {
  const spread = openSpread();
  if (!spread) return;
  const count = blankCount();
  const { look } = useLayouts.getState();
  await busy(async () => {
    await useAlbum.getState().run(() => commands.layoutApply(spread.id, layout, count, look));
  });
}

/** Keeps the open spread's photo frames as a layout of the user's own. */
export async function saveLayout(): Promise<void> {
  const spread = openSpread();
  const { say } = useAlbum.getState();
  if (!inApp || !spread) return;
  await busy(async () => {
    try {
      say(await commands.layoutSave(spread.id));
      await reload();
    } catch (err) {
      say(errorMessage(err));
    }
  });
}

/** Forgets a saved layout. */
export async function removeLayout(id: string): Promise<void> {
  const { say } = useAlbum.getState();
  if (!inApp) return;
  await busy(async () => {
    try {
      await commands.layoutRemove(id);
      say("Removed the saved layout");
      await reload();
    } catch (err) {
      say(errorMessage(err));
    }
  });
}

async function reload(): Promise<void> {
  const { spread, key } = useLayouts.getState();
  if (spread !== null && key !== null) await loadLayouts(spread, key, true);
}
