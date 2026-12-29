/**
 * The client's comments on the open album's proofs (Step 11): importing a comments file,
 * the comments with their spreads and pins, marking them done, and the one picked in the editor.
 * They reload when the album changes (a spread edited since the proof says so) and when Claude
 * Code imports a file. With them come where the client stands on each page and on the album
 * (Step 11.3), and a spread then and now.
 */

import {
  type AlbumApprovalView,
  type ClientFileView,
  type CompareView,
  commands,
  events,
  type PageStatusView,
} from "@pixalbum/bindings";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import {
  importedLine,
  type Numbered,
  nextSpread,
  numbered,
  onSpread,
  openCounts,
} from "../lib/comments";
import { coverAlbum } from "../lib/cover";
import { useAlbum } from "./album";
import { useEditor } from "./editor";
import { useLayouts } from "./layouts";
import { useShare } from "./share";

interface CommentsState {
  albumId: string | null;
  files: ClientFileView[];
  comments: Numbered[];
  /** Open comments by spread id. */
  counts: Map<number, number>;
  /** The comment picked in the panel or by its pin. */
  selected: string | null;
  busy: boolean;
  error: string | null;
  /** The last import's line, for the Export page. */
  note: string | null;
  /** Where the client stands on each page, by spread id (the cover's too). */
  pages: Map<number, PageStatusView>;
  /** The client's approval of the album, when that is their latest word. */
  album: AlbumApprovalView | null;
  /** The spread then and now, while the comparison shows. */
  compare: { spread: number; view: CompareView | null; error: string | null } | null;

  load: (albumId: string) => Promise<void>;
  /** Asks for the client's file and imports it; returns the line to show, or null. */
  importFile: (albumId: string) => Promise<string | null>;
  setDone: (key: string, done: boolean) => Promise<void>;
  select: (key: string | null) => void;
  /** Shows spread `spread` as the latest proof showed it beside how it is now. */
  openCompare: (spread: number, width: number) => Promise<void>;
  closeCompare: () => void;
  reset: () => void;
}

const EMPTY = {
  albumId: null,
  files: [],
  comments: [],
  counts: new Map<number, number>(),
  selected: null,
  busy: false,
  error: null,
  note: null,
  pages: new Map<number, PageStatusView>(),
  album: null,
  compare: null,
};

export const useComments = create<CommentsState>()((set, get) => ({
  ...EMPTY,

  load: async (albumId) => {
    if (!inApp) return;
    if (get().albumId !== albumId) set({ ...EMPTY, albumId });
    try {
      const got = await commands.proofComments(albumId);
      if (get().albumId !== albumId) return;
      const comments = numbered(got.comments);
      const selected = comments.some((c) => c.key === get().selected) ? get().selected : null;
      set({
        files: got.files,
        comments,
        counts: openCounts(comments),
        selected,
        pages: new Map(got.pages.map((p) => [p.spread, p])),
        album: got.album,
        error: null,
      });
    } catch (err) {
      if (get().albumId === albumId) set({ error: errorMessage(err) });
    }
  },

  importFile: async (albumId) => {
    if (!inApp || get().busy) return null;
    const path = await openDialog({
      title: "Choose the comments file the client saved",
      filters: [{ name: "Client comments", extensions: ["json"] }],
    });
    if (typeof path !== "string") return null;
    set({ busy: true, error: null });
    try {
      const line = importedLine(await commands.proofCommentsImport(albumId, path));
      set({ note: line });
      // The list is the open album's; another album's import only reports.
      if (useAlbum.getState().view?.album.id === albumId) await get().load(albumId);
      return line;
    } catch (err) {
      set({ error: errorMessage(err) });
      return null;
    } finally {
      set({ busy: false });
    }
  },

  setDone: async (key, done) => {
    const { albumId } = get();
    if (!inApp || !albumId) return;
    // Shown at once; the reload confirms it.
    const comments = get().comments.map((c) => (c.key === key ? { ...c, done } : c));
    set({ comments, counts: openCounts(comments) });
    try {
      await commands.proofCommentDone(albumId, key, done);
    } catch (err) {
      set({ error: errorMessage(err) });
    }
    await get().load(albumId);
  },

  select: (key) => set({ selected: key }),

  openCompare: async (spread, width) => {
    const { albumId } = get();
    if (!inApp || !albumId) return;
    set({ compare: { spread, view: null, error: null } });
    try {
      const view = await commands.proofCompare(albumId, spread, Math.round(width));
      if (get().compare?.spread === spread) set({ compare: { spread, view, error: null } });
    } catch (err) {
      if (get().compare?.spread === spread) {
        set({ compare: { spread, view: null, error: errorMessage(err) } });
      }
    }
  },

  closeCompare: () => set({ compare: null }),

  reset: () => set({ ...EMPTY }),
}));

/** The editor's spreads in strip order: the cover first when there is one. */
function stripOrder(): number[] {
  const view = useAlbum.getState().view;
  if (!view) return [];
  const ids = view.album.spreads.map((s) => s.id);
  const cover = coverAlbum(view)?.spreads[0]?.id;
  return cover === undefined ? ids : [cover, ...ids];
}

/**
 * Opens the next spread with open client comments, with the Comments tab and its first open
 * comment picked. Returns whether there was one.
 */
export function nextComment(): boolean {
  const { counts, comments, select } = useComments.getState();
  const id = nextSpread(stripOrder(), counts, useEditor.getState().spreadId);
  if (id === null) return false;
  useEditor.getState().openSpread(id);
  useLayouts.getState().setTab("comments");
  select(onSpread(comments, id)[0]?.key ?? null);
  return true;
}

let timer: ReturnType<typeof setTimeout> | undefined;

// A new album loads its comments; an edit reloads them (soon after), for "changed since".
useAlbum.subscribe((s, prev) => {
  const id = s.view?.album.id ?? null;
  if (id !== (prev.view?.album.id ?? null)) {
    clearTimeout(timer);
    if (id) void useComments.getState().load(id);
    else useComments.getState().reset();
  } else if (id && s.view?.album.revision !== prev.view?.album.revision) {
    if (useComments.getState().files.length === 0) return;
    clearTimeout(timer);
    timer = setTimeout(() => void useComments.getState().load(id), 400);
  }
});

/** Follows comments that come in from Claude Code's imports or a shared proof. Returns the unsubscribe. */
export async function followComments(): Promise<() => void> {
  if (!inApp) return () => {};
  return events.commentsImportedEvent.listen((e) => {
    const { album, summary } = e.payload;
    const live = useShare.getState().view?.album === album;
    const note = `${live ? "Received" : "Imported"} ${summary}.`;
    useComments.setState({ note });
    if (useAlbum.getState().view?.album.id !== album) return;
    void useComments.getState().load(album);
    if (live) useAlbum.setState((s) => ({ message: note, messageKey: s.messageKey + 1 }));
  });
}
