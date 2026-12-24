import { commands, type ExportSettings, type Issue_Serialize as Issue } from "@pixalbum/bindings";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { groupIssues, settingsProblem } from "../lib/exportSettings";

/** Settings save and re-check this long after the last change. */
const SETTLE_MS = 350;

interface ExportState {
  /** The album whose settings are loaded. */
  albumId: string | null;
  settings: ExportSettings | null;
  /** Where files go unless another folder is chosen. */
  defaultFolder: string | null;
  /** A folder chosen with Change…; null for the default. */
  folder: string | null;
  /** What the last check found; null until one finishes. */
  issues: Issue[] | null;
  checking: boolean;
  /** The export started from this page, and where its files go. */
  started: { job: number; folder: string } | null;
  error: string | null;

  /** Loads an album's saved settings and checks it; for the album already loaded, checks again. */
  load: (albumId: string) => Promise<void>;
  /** Changes settings: they save and the album is checked again once changes settle. */
  change: (patch: Partial<ExportSettings>) => void;
  check: () => Promise<void>;
  /** Starts the export. Returns whether it started. */
  start: () => Promise<boolean>;
  /** From the palette: loads and checks the album, then exports it unless the check stops it. */
  exportAlbum: (albumId: string) => Promise<void>;
  chooseFolder: () => Promise<void>;
  useDefaultFolder: () => void;
  chooseProfile: () => Promise<void>;
  /** Shows the files of the last export, or of the default folder. */
  showFiles: () => Promise<void>;
  /** Forgets everything, e.g. when the project closes. */
  reset: () => void;
}

const EMPTY = {
  albumId: null,
  settings: null,
  defaultFolder: null,
  folder: null,
  issues: null,
  checking: false,
  started: null,
  error: null,
} as const;

let timer: ReturnType<typeof setTimeout> | undefined;
/** Counts checks, so an older answer never replaces a newer one. */
let checks = 0;

export const useExport = create<ExportState>()((set, get) => {
  const settle = () => {
    clearTimeout(timer);
    timer = setTimeout(() => {
      const { albumId, settings } = get();
      if (!albumId || !settings || settingsProblem(settings)) return;
      commands
        .exportSettingsSave(albumId, settings)
        .catch((err: unknown) => set({ error: errorMessage(err) }));
      void get().check();
    }, SETTLE_MS);
  };

  return {
    ...EMPTY,

    load: async (albumId) => {
      if (!inApp) return;
      if (get().albumId === albumId && get().settings) {
        await get().check();
        return;
      }
      clearTimeout(timer);
      set({ ...EMPTY, albumId });
      try {
        const setup = await commands.exportSetup(albumId);
        if (get().albumId !== albumId) return;
        set({ settings: setup.settings, defaultFolder: setup.folder });
        await get().check();
      } catch (err) {
        if (get().albumId === albumId) set({ error: errorMessage(err) });
      }
    },

    change: (patch) => {
      const settings = get().settings;
      if (!settings) return;
      set({ settings: { ...settings, ...patch }, error: null });
      settle();
    },

    check: async () => {
      const { albumId, settings } = get();
      if (!inApp || !albumId || !settings || settingsProblem(settings)) return;
      const n = ++checks;
      set({ checking: true });
      try {
        const issues = await commands.exportPreflight(albumId, settings);
        if (n === checks) set({ issues, checking: false });
      } catch (err) {
        if (n === checks) set({ error: errorMessage(err), checking: false });
      }
    },

    start: async () => {
      const { albumId, settings, folder } = get();
      if (!inApp || !albumId || !settings) return false;
      const problem = settingsProblem(settings);
      if (problem) {
        set({ error: problem });
        return false;
      }
      clearTimeout(timer);
      set({ error: null });
      try {
        const started = await commands.exportStart(albumId, settings, folder);
        set({ started });
        return true;
      } catch (err) {
        set({ error: errorMessage(err) });
        void get().check();
        return false;
      }
    },

    exportAlbum: async (albumId) => {
      await get().load(albumId);
      const issues = get().issues;
      if (issues && groupIssues(issues).errors.length === 0) await get().start();
    },

    chooseFolder: async () => {
      const { folder, defaultFolder } = get();
      const picked = await openDialog({
        directory: true,
        title: "Choose a folder for the print files",
        defaultPath: folder ?? defaultFolder ?? undefined,
      });
      if (typeof picked === "string") set({ folder: picked, error: null });
    },

    useDefaultFolder: () => set({ folder: null }),

    chooseProfile: async () => {
      const picked = await openDialog({
        title: "Choose the lab's ICC profile",
        filters: [{ name: "ICC profiles", extensions: ["icc", "icm"] }],
      });
      if (typeof picked === "string") get().change({ profile: { kind: "icc", path: picked } });
    },

    showFiles: async () => {
      const { started, folder, defaultFolder } = get();
      const where = started?.folder ?? folder ?? defaultFolder;
      if (!inApp || !where) return;
      try {
        await commands.exportOpenFolder(where);
      } catch (err) {
        set({ error: errorMessage(err) });
      }
    },

    reset: () => {
      clearTimeout(timer);
      set({ ...EMPTY });
    },
  };
});
