/**
 * Soft-proofing in the editor: whether the proof shows, with marks and paper white or not, and
 * the latest proof the app drew. A request waits a moment after the last change (an edit, the
 * spread, the switches, the width) and a reply for an older request is dropped.
 */

import { commands } from "@pixalbum/bindings";
import { create } from "zustand";
import { proofUrl } from "../lib/pxa";

/** How long the proof waits after the last change, in milliseconds. */
const WAIT_MS = 250;

/** What a proof was asked for. */
export interface ProofAsk {
  spread: number;
  width: number;
  marks: boolean;
  paper: boolean;
  /** Changes whenever the album does (its view object), so an edit draws the proof again. */
  album: object;
}

export interface ShownProof {
  spread: number;
  url: string;
  outOfGamut: number;
  profile: string;
  builtin: boolean;
}

interface ProofState {
  on: boolean;
  marks: boolean;
  paper: boolean;
  shown: ShownProof | null;
  error: string | null;
  toggle: () => void;
  setMarks: (marks: boolean) => void;
  setPaper: (paper: boolean) => void;
  /** Asks for a proof of `ask` once nothing has changed for a moment. */
  ask: (ask: ProofAsk) => void;
}

let timer: ReturnType<typeof setTimeout> | undefined;
let asked = 0;
let last: ProofAsk | null = null;

export const useProof = create<ProofState>((set, get) => ({
  on: false,
  marks: true,
  paper: false,
  shown: null,
  error: null,
  toggle: () => {
    const on = !get().on;
    if (!on) {
      clearTimeout(timer);
      asked += 1;
      last = null;
    }
    set({ on, shown: on ? get().shown : null, error: null });
  },
  setMarks: (marks) => set({ marks }),
  setPaper: (paper) => set({ paper }),
  ask: (ask) => {
    if (!get().on || (last && sameAsk(last, ask))) return;
    last = ask;
    clearTimeout(timer);
    const mine = ++asked;
    timer = setTimeout(() => {
      void commands.spreadProof(ask.spread, ask.width, ask.paper, ask.marks).then(
        (proof) => {
          if (mine !== asked || !get().on) return;
          set({
            shown: {
              spread: ask.spread,
              url: proofUrl(proof.token),
              outOfGamut: proof.outOfGamut ?? 0,
              profile: proof.profile,
              builtin: proof.builtin,
            },
            error: null,
          });
        },
        (e: unknown) => {
          if (mine !== asked) return;
          last = null;
          set({ error: errorText(e) });
        },
      );
    }, WAIT_MS);
  },
}));

export function sameAsk(a: ProofAsk, b: ProofAsk): boolean {
  return (
    a.spread === b.spread &&
    a.width === b.width &&
    a.marks === b.marks &&
    a.paper === b.paper &&
    a.album === b.album
  );
}

function errorText(e: unknown): string {
  if (e && typeof e === "object" && "message" in e) return String(e.message);
  return "The proof could not be drawn.";
}
