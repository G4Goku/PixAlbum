import { commands, type ProofRoundView } from "@pixalbum/bindings";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { waitForJob } from "./jobs";

interface ProofsState {
  /** The album whose proofs are listed. */
  albumId: string | null;
  /** Newest first; null until loaded. */
  rounds: ProofRoundView[] | null;
  /** The studio name from Settings, shown on proofs. */
  studio: string;
  /** The proof started from the app, until the next load of another album. */
  started: { job: number; round: number } | null;
  error: string | null;

  load: (albumId: string) => Promise<void>;
  /** Starts the album's next proof; the list reloads when it ends. Returns whether it started. */
  make: (albumId: string) => Promise<boolean>;
  showFolder: (n: number) => Promise<void>;
  reset: () => void;
}

const EMPTY = { albumId: null, rounds: null, studio: "", started: null, error: null } as const;

export const useProofs = create<ProofsState>()((set, get) => ({
  ...EMPTY,

  load: async (albumId) => {
    if (!inApp) return;
    if (get().albumId !== albumId) set({ ...EMPTY, albumId });
    try {
      const [rounds, settings] = await Promise.all([
        commands.proofRounds(albumId),
        commands.settingsGet(),
      ]);
      if (get().albumId === albumId) set({ rounds, studio: settings.studioName, error: null });
    } catch (err) {
      if (get().albumId === albumId) set({ error: errorMessage(err) });
    }
  },

  make: async (albumId) => {
    if (!inApp) return false;
    set({ error: null });
    try {
      const started = await commands.proofMake(albumId);
      if (get().albumId !== albumId) set({ ...EMPTY, albumId });
      set({ started: { job: started.job, round: started.round } });
      void waitForJob(started.job).then(() => get().load(albumId));
      return true;
    } catch (err) {
      set({ error: errorMessage(err) });
      return false;
    }
  },

  showFolder: async (n) => {
    const { albumId } = get();
    if (!inApp || !albumId) return;
    try {
      await commands.proofOpenFolder(albumId, n);
    } catch (err) {
      set({ error: errorMessage(err) });
    }
  },

  reset: () => set({ ...EMPTY }),
}));
