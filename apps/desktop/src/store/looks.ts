import { commands, type LookEntry } from "@pixalbum/bindings";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { forgetLook, forgetProjectLooks } from "../lib/editor/looks";
import { useAlbum } from "./album";

interface LooksState {
  /** The open project's own looks (the built-ins are in `lib/editor/looks`). */
  project: LookEntry[];
  busy: boolean;
  /** Reads the project's looks again (on opening a project). */
  load: () => Promise<void>;
  /** Asks for a `.cube` file and copies it into the project; returns the new look, if any. */
  importLook: () => Promise<LookEntry | null>;
  /** Removes a project look, or says why it stays. */
  removeLook: (id: string) => Promise<boolean>;
}

const say = (text: string) => useAlbum.getState().say(text);

export const useLooks = create<LooksState>()((set, get) => ({
  project: [],
  busy: false,

  load: async () => {
    if (!inApp) return;
    forgetProjectLooks();
    try {
      const all = await commands.looksList();
      set({ project: all.filter((l) => !l.builtin) });
    } catch {
      set({ project: [] });
    }
  },

  importLook: async () => {
    if (!inApp || get().busy) return null;
    const path = await openDialog({
      title: "Choose a look (.cube file)",
      filters: [{ name: "Looks", extensions: ["cube"] }],
    });
    if (typeof path !== "string") return null;
    set({ busy: true });
    try {
      const look = await commands.lookImport(path);
      await get().load();
      say(`Added the look ${look.name}`);
      return look;
    } catch (err) {
      say(errorMessage(err));
      return null;
    } finally {
      set({ busy: false });
    }
  },

  removeLook: async (id) => {
    if (!inApp || get().busy) return false;
    const name = get().project.find((l) => l.id === id)?.name ?? id;
    set({ busy: true });
    try {
      await commands.lookRemove(id);
      forgetLook(id);
      await get().load();
      say(`Removed the look ${name}`);
      return true;
    } catch (err) {
      say(errorMessage(err));
      return false;
    } finally {
      set({ busy: false });
    }
  },
}));
