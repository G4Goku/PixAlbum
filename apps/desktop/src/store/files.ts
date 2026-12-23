import { commands, events } from "@pixalbum/bindings";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { pickFolder } from "./project";

/** Look again when the window comes back into focus, at most this often (a drive plugged in). */
const RECHECK_MS = 60_000;

interface FilesState {
  /** The project the count belongs to. */
  project: string | null;
  /** Photos whose files cannot be found. */
  missing: number;
  /** Why relinking could not start. */
  error: string | null;
  lastCheck: number;

  /** A project opened: forget the old count and look for its files. */
  opened: (project: string) => void;
  /** Looks for the files again, unless that was done in the last minute (`force` skips that). */
  check: (force?: boolean) => void;
  /** Asks for a folder and searches it for the missing photos. */
  relink: () => Promise<void>;
}

export const useFiles = create<FilesState>()((set, get) => ({
  project: null,
  missing: 0,
  error: null,
  lastCheck: 0,

  opened: (project) => {
    set({ project, missing: 0, error: null, lastCheck: 0 });
    get().check(true);
  },

  check: (force = false) => {
    const { project, lastCheck } = get();
    if (!inApp || project === null) return;
    if (!force && Date.now() - lastCheck < RECHECK_MS) return;
    set({ lastCheck: Date.now() });
    commands.filesCheck().catch(() => {});
  },

  relink: async () => {
    if (!inApp) return;
    set({ error: null });
    const folder = await pickFolder("", "Choose the folder that has the missing photos");
    if (!folder) return;
    try {
      await commands.filesRelink(folder);
    } catch (err) {
      set({ error: errorMessage(err) });
    }
  },
}));

/** Keeps the missing count current and looks again when the window regains focus. */
export async function followFiles(): Promise<() => void> {
  if (!inApp) return () => {};
  const stop = await events.filesCheckedEvent.listen((e) => {
    if (e.payload.project === useFiles.getState().project) {
      useFiles.setState({ missing: e.payload.missing });
    }
  });
  // The app window's own focus event: the page's "focus" does not fire when the window is
  // restored or switched to.
  const stopFocus = await getCurrentWindow().onFocusChanged(({ payload: focused }) => {
    if (focused) useFiles.getState().check();
  });
  return () => {
    stop();
    stopFocus();
  };
}
