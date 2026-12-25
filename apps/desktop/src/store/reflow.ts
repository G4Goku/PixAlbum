import { commands, type Preset_Serialize as Preset } from "@pixalbum/bindings";
import { create } from "zustand";
import { copyName, sameSize } from "../lib/album";
import { errorMessage, inApp } from "../lib/app";
import { useAlbum } from "./album";

/** The album to copy. */
export interface ReflowSource {
  id: string;
  name: string;
  preset: Preset;
}

interface ReflowState {
  /** The album the dialog copies; null while it is closed. */
  source: ReflowSource | null;
  preset: Preset | null;
  name: string;
  /** The user typed a name, so picking a size no longer changes it. */
  named: boolean;
  busy: boolean;
  error: string | null;
  start: (source: ReflowSource) => void;
  pick: (preset: Preset) => void;
  setName: (name: string) => void;
  close: () => void;
  /** Makes the copy and opens it. */
  run: () => Promise<void>;
}

const CLOSED = {
  source: null,
  preset: null,
  name: "",
  named: false,
  busy: false,
  error: null,
};

export const useReflow = create<ReflowState>()((set, get) => ({
  ...CLOSED,

  start: (source) => {
    set({ ...CLOSED, source, name: source.name });
    void useAlbum.getState().loadPresets();
  },

  pick: (preset) => {
    const { source, named, name } = get();
    if (!source || sameSize(preset, source.preset)) return;
    set({ preset, error: null, name: named ? name : copyName(source.name, preset) });
  },

  setName: (name) => set({ name, named: true }),

  close: () => set(CLOSED),

  run: async () => {
    const { source, preset, name, busy } = get();
    if (!source || !preset || busy) return;
    if (!inApp) {
      set({ error: "Copies need the PixAlbum desktop app." });
      return;
    }
    set({ busy: true, error: null });
    try {
      const view = await commands.albumReflow(source.id, preset, name.trim() || null);
      set(CLOSED);
      useAlbum.getState().adopt(view, view.message ?? `Copied at ${preset.name}.`);
    } catch (err) {
      set({ busy: false, error: errorMessage(err) });
    }
  },
}));
