import { commands, type ProjectInfo, type RecentProject } from "@pixalbum/bindings";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { withPhotoCount } from "../lib/library";
import { useJobs } from "./jobs";

const DESKTOP_ONLY = "Projects need the PixAlbum desktop app.";
const LAST_PARENT_KEY = "pixalbum.lastProjectParent";

interface ProjectState {
  current: ProjectInfo | null;
  recent: RecentProject[];
  busy: boolean;
  /** Shown on the start view until the next action. */
  error: string | null;
  newDialogOpen: boolean;
  /** Reads the open project and the recent list from Rust (also after a UI reload). */
  load: () => Promise<void>;
  /** Returns an error message for the dialog, or null when the project was created and opened. */
  create: (parent: string, name: string) => Promise<string | null>;
  open: (path: string) => Promise<void>;
  /** Shows the folder picker, then opens the chosen `.pxa` folder. */
  pickAndOpen: () => Promise<void>;
  close: () => Promise<void>;
  forget: (path: string) => Promise<void>;
  setNewDialogOpen: (open: boolean) => void;
  /** Applies a photo count reported for the project at `path`, if it is still the open one. */
  setPhotoCount: (path: string, photoCount: number) => void;
}

export const useProject = create<ProjectState>()((set, get) => {
  /** Runs one project action with the busy flag set, and refreshes the recent list after it. */
  async function run(action: () => Promise<void>): Promise<string | null> {
    if (!inApp) {
      set({ error: DESKTOP_ONLY });
      return DESKTOP_ONLY;
    }
    set({ busy: true, error: null });
    const before = get().current?.path;
    try {
      await action();
      // Summaries of ended jobs belong to the project that was open before.
      if (get().current?.path !== before) useJobs.getState().clearEnded();
      return null;
    } catch (err) {
      const error = errorMessage(err);
      set({ error });
      return error;
    } finally {
      const recent = await commands.projectRecent().catch(() => get().recent);
      set({ busy: false, recent });
    }
  }

  return {
    current: null,
    recent: [],
    busy: false,
    error: null,
    newDialogOpen: false,

    load: async () => {
      if (!inApp) return;
      try {
        const [current, recent] = await Promise.all([
          commands.projectCurrent(),
          commands.projectRecent(),
        ]);
        set({ current, recent });
      } catch (err) {
        set({ error: errorMessage(err) });
      }
    },

    create: async (parent, name) => {
      const error = await run(async () => {
        const current = await commands.projectCreate(parent, name);
        localStorage.setItem(LAST_PARENT_KEY, parent);
        set({ current, newDialogOpen: false });
      });
      // A failed create is reported in the dialog, not on the start view behind it.
      if (error) set({ error: null });
      return error;
    },

    open: async (path) => {
      await run(async () => {
        set({ current: await commands.projectOpen(path) });
      });
    },

    pickAndOpen: async () => {
      if (!inApp) {
        set({ error: DESKTOP_ONLY });
        return;
      }
      const path = await openDialog({
        directory: true,
        title: "Open a PixAlbum project (.pxa folder)",
      });
      if (typeof path === "string") await get().open(path);
    },

    close: async () => {
      await run(async () => {
        await commands.projectClose();
        set({ current: null });
      });
    },

    forget: async (path) => {
      await run(async () => {
        await commands.projectForget(path);
      });
    },

    setNewDialogOpen: (newDialogOpen) => set({ newDialogOpen }),

    setPhotoCount: (path, photoCount) =>
      set((s) => ({ current: withPhotoCount(s.current, path, photoCount) })),
  };
});

/** Where the New Project dialog starts: the last folder used, else `Documents\PixAlbum`. */
export async function defaultProjectParent(): Promise<string> {
  const last = localStorage.getItem(LAST_PARENT_KEY);
  if (last) return last;
  return inApp ? commands.projectDefaultParent() : "";
}

/** Folder picker for the New Project dialog. Returns null when cancelled. */
export async function pickFolder(
  defaultPath: string,
  title = "Choose where to save the project",
): Promise<string | null> {
  if (!inApp) return null;
  const path = await openDialog({
    directory: true,
    defaultPath: defaultPath || undefined,
    title,
  });
  return typeof path === "string" ? path : null;
}
