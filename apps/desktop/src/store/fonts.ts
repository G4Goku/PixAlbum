import { commands, type FontEntry } from "@pixalbum/bindings";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { changeOwnFonts } from "../lib/editor/fonts";
import { addedText, removedText } from "../lib/ownFonts";
import { useAlbum } from "./album";

interface FontsState {
  /** The user's own fonts, by name. */
  own: FontEntry[];
  /** Counts changes of the list: what draws text draws again. */
  version: number;
  busy: boolean;
  /** What the last add or remove did, when there is more to say than its success. */
  note: string | null;
  load: () => Promise<void>;
  /** Asks for font files and adds them; returns the families added. */
  add: () => Promise<string[]>;
  /** Adds the font files at `paths`. */
  addFiles: (paths: string[]) => Promise<string[]>;
  /** Takes a font out of the list; albums that use it keep their copy. */
  remove: (family: string) => Promise<void>;
}

const say = (text: string) => useAlbum.getState().say(text);

export const useFonts = create<FontsState>()((set, get) => {
  const work = async <T>(run: () => Promise<T>, otherwise: T): Promise<T> => {
    if (!inApp || get().busy) return otherwise;
    set({ busy: true, note: null });
    try {
      return await run();
    } catch (err) {
      set({ note: errorMessage(err) });
      return otherwise;
    } finally {
      set({ busy: false });
    }
  };

  return {
    own: [],
    version: 0,
    busy: false,
    note: null,

    load: async () => {
      if (!inApp) return;
      try {
        const own = await commands.fontsList();
        changeOwnFonts(own);
        set((s) => ({ own, version: s.version + 1 }));
      } catch (err) {
        set({ note: errorMessage(err) });
      }
    },

    add: async () => {
      if (!inApp || get().busy) return [];
      const paths = await openDialog({
        title: "Choose fonts (.ttf or .otf files)",
        multiple: true,
        filters: [{ name: "Fonts", extensions: ["ttf", "otf"] }],
      });
      return paths ? get().addFiles(paths) : [];
    },

    addFiles: (paths) =>
      work(async () => {
        const added = await commands.fontsAdd(paths);
        await get().load();
        const { message, note } = addedText(added);
        if (message) say(message);
        set({ note });
        return added.families;
      }, []),

    remove: (family) =>
      work(async () => {
        const albums = await commands.fontRemove(family);
        await get().load();
        say(`Removed the font ${family}`);
        set({ note: removedText(family, albums) });
      }, undefined),
  };
});
