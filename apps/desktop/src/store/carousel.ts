import { type AlbumView_Serialize as AlbumView, type Band, commands } from "@pixalbum/bindings";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { carouselSpreads } from "../lib/carousel";

type Album = AlbumView["album"];

interface CarouselState {
  /** The album the choices below are for. */
  albumId: string | null;
  /** Spread ids; empty means every spread. */
  spreads: number[];
  /** Start with the front cover, when the album has one. */
  cover: boolean;
  band: Band;
  /** The carousel started from the app for this album. */
  job: number | null;
  error: string | null;

  /** Starts afresh for another album; the band colour is kept. */
  open: (albumId: string) => void;
  change: (set: Partial<Pick<CarouselState, "spreads" | "cover" | "band">>) => void;
  /** Starts a carousel with the choices made. */
  make: (album: Album) => Promise<void>;
  showFolder: () => Promise<void>;
  reset: () => void;
}

const EMPTY = { albumId: null, spreads: [], cover: true, job: null, error: null };

export const useCarousel = create<CarouselState>()((set, get) => ({
  ...EMPTY,
  band: "white",

  open: (albumId) => {
    if (get().albumId !== albumId) set({ ...EMPTY, albumId });
  },

  change: (choices) => set(choices),

  make: async (album) => {
    if (!inApp) return;
    get().open(album.id);
    set({ error: null });
    const { spreads, cover, band } = get();
    const ids = carouselSpreads(
      spreads,
      album.spreads.map((s) => s.id),
    );
    try {
      const started = await commands.carouselMake(album.id, ids, cover, band);
      if (get().albumId === album.id) set({ job: started.job });
    } catch (err) {
      if (get().albumId === album.id) set({ error: errorMessage(err) });
    }
  },

  showFolder: async () => {
    if (!inApp) return;
    try {
      await commands.carouselShow();
    } catch (err) {
      set({ error: errorMessage(err) });
    }
  },

  reset: () => set({ ...EMPTY }),
}));
