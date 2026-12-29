import { commands, type ShareView } from "@pixalbum/bindings";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";

interface ShareState {
  /** The proof shared on the studio's network now, or null. */
  view: ShareView | null;
  busy: boolean;
  error: string | null;
  /** Shares the album's latest proof. Returns whether it is shared. */
  start: (album: string) => Promise<boolean>;
  stop: () => Promise<void>;
  /** Reads what the app shares now (after a project change, a new proof). */
  load: () => Promise<void>;
}

export const useShare = create<ShareState>()((set) => ({
  view: null,
  busy: false,
  error: null,

  start: async (album) => {
    if (!inApp) return false;
    set({ busy: true, error: null });
    try {
      set({ view: await commands.shareStart(album), busy: false });
      return true;
    } catch (err) {
      set({ busy: false, error: errorMessage(err) });
      return false;
    }
  },

  stop: async () => {
    if (!inApp) return;
    set({ busy: true, error: null });
    try {
      await commands.shareStop();
      set({ view: null, busy: false });
    } catch (err) {
      set({ busy: false, error: errorMessage(err) });
    }
  },

  load: async () => {
    if (!inApp) return;
    try {
      set({ view: await commands.shareState() });
    } catch (err) {
      set({ error: errorMessage(err) });
    }
  },
}));
