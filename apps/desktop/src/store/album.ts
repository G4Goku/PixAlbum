import {
  type AlbumCatalog,
  type AlbumSummary_Serialize as AlbumSummary,
  type AlbumView_Serialize as AlbumView,
  commands,
  type Edit_Deserialize as Edit,
  type NewAlbum_Deserialize as NewAlbum,
  type Preset_Serialize as Preset,
  type VersionInfo,
} from "@pixalbum/bindings";
import { create } from "zustand";
import { dropTarget, insertPosition, moveChanges, selectRange, stepTarget } from "../lib/album";
import { errorMessage, inApp } from "../lib/app";
import { claudeAlbumNote } from "../lib/claudeCode";
import { useProject } from "./project";

export type AlbumDialog = "wizard" | "versions" | "build";
export type SelectHow = "only" | "toggle" | "range";

/** Picks the selection after a change from the spread order before and after it. */
type Choose = (before: number[], after: number[], selection: number[]) => number[];
const keep: Choose = (_, after, sel) => sel.filter((id) => after.includes(id));
const fresh: Choose = (before, after) => after.filter((id) => !before.includes(id));

interface AlbumState {
  /** The project's albums, last changed first; null until loaded. */
  list: AlbumSummary[] | null;
  /** The open album. */
  view: AlbumView | null;
  /** The newest revision the saver reported written, per album id. */
  savedRevision: Record<string, number>;
  /** Why the last save failed; cleared by the next good one. */
  saveProblem: string | null;
  /** Something to know about the open album, such as a recovery. Stays until dismissed. */
  notice: string | null;
  /** Selected spread ids; `cursor` is the one the keyboard is on, `anchor` starts ranges. */
  selection: number[];
  cursor: number | null;
  anchor: number | null;
  /** What the last change did: shown briefly over the spreads. */
  message: string | null;
  messageKey: number;
  /** A failed load, open or delete, shown on the album list. */
  error: string | null;
  dialog: AlbumDialog | null;
  catalog: AlbumCatalog | null;
  presets: Preset[] | null;
  versions: VersionInfo[] | null;

  load: () => Promise<void>;
  loadCatalog: () => Promise<void>;
  loadPresets: () => Promise<void>;
  loadVersions: () => Promise<void>;
  /** Returns an error message for the wizard, or null when the album was made and opened. */
  create: (spec: NewAlbum) => Promise<string | null>;
  open: (id: string) => Promise<void>;
  close: () => Promise<void>;
  remove: (id: string) => Promise<void>;
  edit: (edits: Edit[], label?: string) => Promise<void>;
  /** Runs another command that changes the album and returns its view, such as a layout. */
  run: (call: () => Promise<AlbumView>) => Promise<boolean>;
  undo: () => Promise<void>;
  redo: () => Promise<void>;
  rename: (name: string) => Promise<void>;
  addSpread: () => Promise<void>;
  duplicateSelected: () => Promise<void>;
  deleteSelected: () => Promise<void>;
  moveSelected: (delta: -1 | 1) => Promise<void>;
  /** Moves `ids` into the gap before position `gap` of the current order. */
  drop: (ids: number[], gap: number) => Promise<void>;
  select: (id: number, how: SelectHow) => void;
  selectAll: () => void;
  clearSelection: () => void;
  /** Moves the keyboard one spread; `extend` grows the selection from the anchor. */
  step: (delta: -1 | 1, extend: boolean) => void;
  /** Returns an error message for the dialog, or null when saved. */
  saveVersion: (label: string) => Promise<string | null>;
  restoreVersion: (file: string) => Promise<void>;
  /** Returns the saved size, or an error message. */
  savePreset: (preset: Preset) => Promise<Preset | string>;
  setDialog: (dialog: AlbumDialog | null) => void;
  dismissNotice: () => void;
  say: (text: string) => void;
  applySaved: (id: string, revision: number, problem: string | null) => void;
  /** Claude Code changed an album, or opened one to change it: show it and say what it did. */
  applyClaude: (view: AlbumView, opened: boolean) => void;
  /** An album the app made by itself (the sample's, a copy at another size): open it, say `note`. */
  adopt: (view: AlbumView, note: string) => void;
  /** Another project opened or the project closed. */
  reset: () => void;
}

const EMPTY = {
  list: null,
  view: null,
  savedRevision: {},
  saveProblem: null,
  notice: null,
  selection: [],
  cursor: null,
  anchor: null,
  error: null,
  dialog: null,
  versions: null,
} satisfies Partial<AlbumState>;

export function spreadIds(view: AlbumView | null): number[] {
  return view?.album.spreads.map((s) => s.id) ?? [];
}

/** Whether every change to the open album is on disk. */
export function isSaved(s: Pick<AlbumState, "view" | "savedRevision">): boolean {
  if (!s.view) return true;
  return s.view.saved || (s.savedRevision[s.view.album.id] ?? -1) >= s.view.album.revision;
}

export const useAlbum = create<AlbumState>()((set, get) => {
  const say = (text: string) => set((s) => ({ message: text, messageKey: s.messageKey + 1 }));

  /** Runs a change to the open album and picks the selection after it. */
  async function change(call: () => Promise<AlbumView>, pick: Choose = keep): Promise<boolean> {
    if (!inApp || !get().view) return false;
    const before = spreadIds(get().view);
    try {
      const view = await call();
      const selection = pick(before, spreadIds(view), get().selection);
      const last = selection[selection.length - 1] ?? null;
      set((s) => ({
        view,
        selection,
        cursor: last,
        anchor: selection[0] ?? null,
        ...(view.message ? { message: view.message, messageKey: s.messageKey + 1 } : {}),
      }));
      return view.message !== null;
    } catch (err) {
      say(errorMessage(err));
      return false;
    }
  }

  function opened(view: AlbumView) {
    set({
      view,
      notice: view.notice,
      saveProblem: null,
      selection: [],
      cursor: null,
      anchor: null,
      versions: null,
      dialog: null,
    });
  }

  async function refreshList() {
    const list = await commands.albumsList().catch(() => get().list);
    set({ list });
  }

  return {
    ...EMPTY,
    message: null,
    messageKey: 0,
    catalog: null,
    presets: null,

    load: async () => {
      if (!inApp) return;
      try {
        const [list, view] = await Promise.all([commands.albumsList(), commands.albumCurrent()]);
        set({ list, error: null });
        if (view && view.album.id !== get().view?.album.id) opened(view);
      } catch (err) {
        set({ error: errorMessage(err) });
      }
    },

    loadCatalog: async () => {
      if (inApp && !get().catalog) set({ catalog: await commands.albumCatalog() });
    },

    loadPresets: async () => {
      if (inApp) set({ presets: await commands.presetsList() });
    },

    loadVersions: async () => {
      if (!inApp || !get().view) return;
      try {
        set({ versions: await commands.albumVersions() });
      } catch (err) {
        say(errorMessage(err));
      }
    },

    create: async (spec) => {
      if (!inApp) return "Albums need the PixAlbum desktop app.";
      try {
        opened(await commands.albumCreate(spec));
        void refreshList();
        return null;
      } catch (err) {
        return errorMessage(err);
      }
    },

    open: async (id) => {
      if (!inApp) return;
      try {
        set({ error: null });
        opened(await commands.albumOpen(id));
      } catch (err) {
        set({ error: errorMessage(err) });
      }
    },

    close: async () => {
      if (!inApp) return;
      await commands.albumClose().catch((err: unknown) => say(errorMessage(err)));
      set({ view: null, selection: [], cursor: null, anchor: null, notice: null, versions: null });
      await refreshList();
    },

    remove: async (id) => {
      if (!inApp) return;
      const name = get().list?.find((a) => a.id === id)?.name ?? "the album";
      try {
        await commands.albumDelete(id);
        if (get().view?.album.id === id) set({ view: null, selection: [] });
        say(`Deleted “${name}”`);
      } catch (err) {
        set({ error: errorMessage(err) });
      }
      await refreshList();
    },

    edit: async (edits, label) => {
      await change(() => commands.albumEdit(edits, label ?? null));
    },
    run: (call) => change(call),
    undo: async () => {
      await change(() => commands.albumUndo());
    },
    redo: async () => {
      await change(() => commands.albumRedo());
    },

    rename: async (name) => {
      const trimmed = name.trim();
      if (trimmed && trimmed !== get().view?.album.name) {
        await change(() => commands.albumEdit([{ op: "rename", name: trimmed }], null));
      }
    },

    addSpread: async () => {
      const at = insertPosition(spreadIds(get().view), get().selection);
      await change(() => commands.albumEdit([{ op: "addSpreads", at, count: 1 }], null), fresh);
    },

    duplicateSelected: async () => {
      const ids = get().selection;
      if (ids.length === 0) return;
      await change(() => commands.albumEdit([{ op: "duplicateSpreads", ids }], null), fresh);
    },

    deleteSelected: async () => {
      const { selection: ids, view } = get();
      const order = spreadIds(view);
      if (ids.length === 0) return;
      const first = Math.min(...ids.map((id) => order.indexOf(id)).filter((i) => i >= 0));
      const pick: Choose = (_, after) => {
        const id = after[Math.min(first, after.length - 1)];
        return id === undefined ? [] : [id];
      };
      await change(() => commands.albumEdit([{ op: "removeSpreads", ids }], null), pick);
    },

    moveSelected: async (delta) => {
      const { selection: ids, view } = get();
      const order = spreadIds(view);
      const to = stepTarget(order, ids, delta);
      if (to === null || !moveChanges(order, ids, to)) return;
      await change(() => commands.albumEdit([{ op: "moveSpreads", ids, to }], null));
    },

    drop: async (ids, gap) => {
      const order = spreadIds(get().view);
      const to = dropTarget(order, ids, gap);
      if (!moveChanges(order, ids, to)) return;
      set({ selection: ids });
      await change(() => commands.albumEdit([{ op: "moveSpreads", ids, to }], null));
    },

    select: (id, how) => {
      const { selection, anchor, view } = get();
      if (how === "range") {
        set({ selection: selectRange(spreadIds(view), anchor, id), cursor: id });
      } else if (how === "toggle") {
        const on = selection.includes(id);
        set({
          selection: on ? selection.filter((x) => x !== id) : [...selection, id],
          cursor: id,
          anchor: id,
        });
      } else {
        set({ selection: [id], cursor: id, anchor: id });
      }
    },

    selectAll: () => {
      const order = spreadIds(get().view);
      set({ selection: order, anchor: order[0] ?? null, cursor: order[order.length - 1] ?? null });
    },

    clearSelection: () => set({ selection: [], cursor: null, anchor: null }),

    step: (delta, extend) => {
      const { cursor, anchor, view } = get();
      const order = spreadIds(view);
      if (order.length === 0) return;
      const at = cursor === null ? -1 : order.indexOf(cursor);
      const next = order[at < 0 ? 0 : Math.max(0, Math.min(order.length - 1, at + delta))];
      if (next === undefined) return;
      if (extend) {
        const from = anchor ?? cursor ?? next;
        set({ selection: selectRange(order, from, next), cursor: next, anchor: from });
      } else {
        set({ selection: [next], cursor: next, anchor: next });
      }
    },

    saveVersion: async (label) => {
      if (!inApp) return "Versions need the PixAlbum desktop app.";
      try {
        set({ versions: await commands.albumVersionSave(label) });
        say(`Saved version “${label.trim()}”`);
        return null;
      } catch (err) {
        return errorMessage(err);
      }
    },

    restoreVersion: async (file) => {
      if (await change(() => commands.albumVersionRestore(file))) {
        set({ dialog: null });
      }
      await get().loadVersions();
    },

    savePreset: async (preset) => {
      if (!inApp) return "Sizes need the PixAlbum desktop app.";
      try {
        const saved = await commands.presetSave(preset);
        await get().loadPresets();
        return saved;
      } catch (err) {
        return errorMessage(err);
      }
    },

    setDialog: (dialog) => set({ dialog }),
    dismissNotice: () => set({ notice: null }),
    say,

    applySaved: (id, revision, problem) => {
      if (problem) {
        set({ saveProblem: problem });
        return;
      }
      set((s) => ({
        saveProblem: null,
        savedRevision: { ...s.savedRevision, [id]: Math.max(revision, s.savedRevision[id] ?? -1) },
      }));
    },

    adopt: (view, note) => {
      opened(view);
      void refreshList();
      say(note);
    },

    applyClaude: (view, wasOpened) => {
      const current = get().view;
      if (wasOpened || current?.album.id !== view.album.id) {
        opened(view);
        void refreshList();
      } else {
        const selection = keep(spreadIds(current), spreadIds(view), get().selection);
        set({ view, selection, cursor: selection[selection.length - 1] ?? null });
      }
      const note = claudeAlbumNote(view.message, wasOpened, view.album.name);
      if (note) say(note);
    },

    reset: () => set({ ...EMPTY, message: null }),
  };
});

// Albums belong to the project they were made in.
useProject.subscribe((s, prev) => {
  if (s.current?.path !== prev.current?.path) useAlbum.getState().reset();
});
