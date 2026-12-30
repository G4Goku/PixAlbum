/**
 * Room to work: which panels show around the canvas, the small or full app menu, and full
 * screen. Full screen has a layout of its own that starts empty, so leaving it finds the
 * window's panels as they were.
 */

import { getCurrentWindow } from "@tauri-apps/api/window";
import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";
import { errorMessage, inApp } from "../lib/app";
import { useAlbum } from "./album";
import { useEditor } from "./editor";
import { useUi } from "./ui";

/** The panels left and right of the canvas, and the spread strip below it. */
export type Panel = "left" | "right" | "strip";
export type PanelLayout = Record<Panel, boolean>;

const ALL: PanelLayout = { left: true, right: true, strip: true };
const NONE: PanelLayout = { left: false, right: false, strip: false };

/** A layout, and the one hiding everything brings back. */
interface Panels {
  shown: PanelLayout;
  back: PanelLayout;
}

interface PanelsState {
  /** The app menu is a narrow column of icons. */
  smallMenu: boolean;
  /** The spread editor fills the screen. */
  full: boolean;
  inWindow: Panels;
  inFull: Panels;
  toggleMenu: () => void;
  toggle: (panel: Panel) => void;
  /** Hides every panel, or brings back the ones hidden last. */
  toggleAll: () => void;
  show: (panel: Panel) => void;
  /** Full screen works in the spread editor only. */
  setFull: (on: boolean) => void;
}

const anyShown = (l: PanelLayout) => l.left || l.right || l.strip;
const orAll = (l: PanelLayout) => (anyShown(l) ? l : ALL);

/** The panels on screen now. */
export const shownPanels = (s: Pick<PanelsState, "full" | "inWindow" | "inFull">): PanelLayout =>
  (s.full ? s.inFull : s.inWindow).shown;

/** What the next start finds again: never the full-screen layout. */
export const remembered = (s: Pick<PanelsState, "smallMenu" | "inWindow">) => ({
  smallMenu: s.smallMenu,
  inWindow: s.inWindow,
});

const editing = () => useUi.getState().page === "design" && useEditor.getState().spreadId !== null;

export const usePanels = create<PanelsState>()(
  persist(
    (set, get) => {
      const change = (next: (p: Panels) => Panels) =>
        set((s) => (s.full ? { inFull: next(s.inFull) } : { inWindow: next(s.inWindow) }));
      return {
        smallMenu: false,
        full: false,
        inWindow: { shown: ALL, back: ALL },
        inFull: { shown: NONE, back: ALL },
        toggleMenu: () => set((s) => ({ smallMenu: !s.smallMenu })),
        toggle: (panel) =>
          change((p) => ({ ...p, shown: { ...p.shown, [panel]: !p.shown[panel] } })),
        toggleAll: () =>
          change((p) =>
            anyShown(p.shown) ? { shown: NONE, back: p.shown } : { ...p, shown: orAll(p.back) },
          ),
        show: (panel) => {
          if (!shownPanels(get())[panel]) get().toggle(panel);
        },
        setFull: (on) => {
          if (on === get().full || (on && !editing())) return;
          set((s) =>
            on
              ? { full: true, inFull: { shown: NONE, back: orAll(s.inWindow.shown) } }
              : { full: false },
          );
          if (!inApp) return;
          getCurrentWindow()
            .setFullscreen(on)
            .catch((err: unknown) =>
              useAlbum.getState().say(`Full screen did not work: ${errorMessage(err)}`),
            );
        },
      };
    },
    {
      name: "pixalbum.panels",
      storage: createJSONStorage(() => localStorage),
      partialize: (s) => remembered(s),
    },
  ),
);

/** The panels on screen, kept current (a hook). */
export const useShownPanels = (): PanelLayout => usePanels(shownPanels);

// The window stays full screen when its page loads again, but the editor starts closed.
if (inApp) {
  const win = getCurrentWindow();
  void win.isFullscreen().then((on) => (on ? win.setFullscreen(false) : undefined));
}

// Full screen belongs to the open spread: it ends with it, or on another page.
const endWithSpread = () => {
  if (usePanels.getState().full && !editing()) usePanels.getState().setFull(false);
};
useEditor.subscribe(endWithSpread);
useUi.subscribe(endWithSpread);
