import {
  type AlbumView_Serialize as AlbumView,
  commands,
  type SheetPaper,
  type SheetPictures,
} from "@pixalbum/bindings";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";

type Album = AlbumView["album"];

interface ContactSheetState {
  /** For both sheets, kept for the session. */
  paper: SheetPaper;
  pictures: SheetPictures;

  /** The album the choices below are for. */
  albumId: string | null;
  /** Spread ids; empty means every spread. */
  spreads: number[];
  cover: boolean;
  proof: boolean;
  albumJob: number | null;
  albumError: string | null;

  photosJob: number | null;
  photosError: string | null;

  /** Starts afresh for another album; paper and picture size are kept. */
  open: (albumId: string) => void;
  change: (
    set: Partial<Pick<ContactSheetState, "paper" | "pictures" | "spreads" | "cover" | "proof">>,
  ) => void;
  makeOfAlbum: (album: Album) => Promise<void>;
  /** A sheet of these photos, in this order. */
  makeOfPhotos: (ids: readonly number[]) => Promise<void>;
  /** Shows the latest sheet's file; returns what went wrong, if anything. */
  show: () => Promise<string | null>;
  reset: () => void;
}

const ALBUM = {
  albumId: null,
  spreads: [],
  cover: true,
  proof: false,
  albumJob: null,
  albumError: null,
};

export const useContactSheet = create<ContactSheetState>()((set, get) => ({
  paper: "a4",
  pictures: "medium",
  ...ALBUM,
  photosJob: null,
  photosError: null,

  open: (albumId) => {
    if (get().albumId !== albumId) set({ ...ALBUM, albumId });
  },

  change: (choices) => set(choices),

  makeOfAlbum: async (album) => {
    if (!inApp) return;
    get().open(album.id);
    set({ albumError: null });
    const { spreads, cover, proof, paper, pictures } = get();
    // Spreads deleted since they were chosen drop out; none left means every spread.
    const ids = album.spreads.map((s) => s.id).filter((id) => spreads.includes(id));
    try {
      const job = await commands.contactSheetSpreads(album.id, ids, cover, proof, paper, pictures);
      if (get().albumId === album.id) set({ albumJob: job });
    } catch (err) {
      if (get().albumId === album.id) set({ albumError: errorMessage(err) });
    }
  },

  makeOfPhotos: async (ids) => {
    if (!inApp) return;
    set({ photosError: null });
    const { paper, pictures } = get();
    try {
      set({ photosJob: await commands.contactSheetPhotos([...ids], paper, pictures) });
    } catch (err) {
      set({ photosError: errorMessage(err) });
    }
  },

  show: async () => {
    if (!inApp) return null;
    try {
      await commands.contactSheetShow();
      return null;
    } catch (err) {
      return errorMessage(err);
    }
  },

  reset: () => set({ ...ALBUM, photosJob: null, photosError: null }),
}));
