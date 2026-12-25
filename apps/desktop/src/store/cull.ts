import { commands } from "@pixalbum/bindings";
import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";
import { errorMessage, inApp } from "../lib/app";
import { BUCKETS, type BucketId, bestByScore, bucketById, nothingTo } from "../lib/cull";
import { useMarks } from "./marks";
import { usePhotos } from "./photos";

/** The pick count offered first, until the person sets their own. */
export const PICK_DEFAULT = 100;

interface CullState {
  bucket: BucketId;
  /** Photos in each bucket of `BUCKETS`, in that order; null until counted. */
  counts: readonly number[] | null;
  /** Why the buckets could not be counted. */
  error: string | null;
  /** How many photos "Pick the best N" picks. */
  pickCount: number;

  open: (bucket: BucketId) => void;
  setPickCount: (n: number) => void;
  /** Counts every bucket again, soon (coalesces bursts of changes). */
  recount: () => void;
  /** Rejects the photos the open bucket shows: one undo step. */
  rejectListed: () => Promise<void>;
  /** Picks the best-scored photos the open bucket shows: one undo step. */
  pickBest: () => Promise<void>;
}

let timer: ReturnType<typeof setTimeout> | null = null;
let asked = 0;

export const useCull = create<CullState>()(
  persist(
    (set, get) => ({
      bucket: "rejects",
      counts: null,
      error: null,
      pickCount: PICK_DEFAULT,

      open: (bucket) => {
        set({ bucket });
        usePhotos.getState().setScope(bucketById(bucket).filter);
      },

      setPickCount: (n) => set({ pickCount: Math.max(1, Math.min(100_000, Math.floor(n) || 1)) }),

      recount: () => {
        if (!inApp || timer !== null) return;
        timer = setTimeout(() => {
          timer = null;
          const mine = ++asked;
          commands
            .photosCount(BUCKETS.map((b) => b.filter))
            .then((counts) => mine === asked && set({ counts, error: null }))
            .catch((err: unknown) => mine === asked && set({ error: errorMessage(err) }));
        }, 200);
      },

      rejectListed: async () => {
        const ids = usePhotos.getState().list?.ids ?? [];
        if (ids.length === 0) return useMarks.getState().say(nothingTo("reject"));
        await useMarks.getState().markIds([...ids], { flag: -1 });
      },

      pickBest: async () => {
        const list = usePhotos.getState().list;
        const ids = list ? bestByScore(list, get().pickCount) : [];
        if (ids.length === 0) return useMarks.getState().say(nothingTo("pick"));
        await useMarks.getState().markIds(ids, { flag: 1 });
      },
    }),
    {
      name: "pixalbum.cull",
      storage: createJSONStorage(() => localStorage),
      partialize: (s) => ({ bucket: s.bucket, pickCount: s.pickCount }),
    },
  ),
);
