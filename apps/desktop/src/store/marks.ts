import { commands, events, type MarkOutcome_Serialize as MarkOutcome } from "@pixalbum/bindings";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { claudeSaid } from "../lib/claudeCode";
import { type KeyMark, type MarkSet, markTargets, resolveToggle } from "../lib/marking";
import { usePhotos } from "./photos";

interface MarksState {
  /** What the last mark, undo or redo did: shown briefly over the photos. */
  message: string | null;
  /** Changes on every message, so the same text twice still shows again. */
  messageKey: number;
  /** What Undo and Redo would do, for the palette. */
  undoLabel: string | null;
  redoLabel: string | null;

  /** Marks the photos the keyboard is on (see `markTargets`). */
  markCurrent: (set: MarkSet) => Promise<void>;
  /** A mark from a key: label keys toggle, Shift moves to the next photo. */
  markFromKey: (mark: KeyMark) => Promise<void>;
  /** Marks these photos, whatever is selected. */
  markIds: (ids: number[], set: MarkSet) => Promise<void>;
  /** Shows a short message over the photos. */
  say: (text: string) => void;
  undo: () => Promise<void>;
  redo: () => Promise<void>;
  /** A new project starts with an empty history. */
  reset: () => void;
}

export const useMarks = create<MarksState>()((set, get) => {
  async function run(call: () => Promise<MarkOutcome>) {
    if (!inApp) return;
    try {
      const outcome = await call();
      set((s) => ({
        message: outcome.message,
        messageKey: s.messageKey + 1,
        undoLabel: outcome.undo,
        redoLabel: outcome.redo,
      }));
    } catch (err) {
      set((s) => ({ message: errorMessage(err), messageKey: s.messageKey + 1 }));
    }
  }

  function targets(): number[] {
    const p = usePhotos.getState();
    return markTargets(p.view, p.selection, p.list?.ids ?? []);
  }

  return {
    message: null,
    messageKey: 0,
    undoLabel: null,
    redoLabel: null,

    markCurrent: async (change) => {
      const ids = targets();
      if (ids.length === 0) return;
      await run(() => commands.photosMark(ids, change));
    },

    markFromKey: async (mark) => {
      const ids = targets();
      if (ids.length === 0) return;
      const { list, index } = usePhotos.getState();
      const change = resolveToggle(mark, ids, (id) => {
        const i = index.get(id);
        return i === undefined ? 0 : (list?.label[i] ?? 0);
      });
      // Move on straight away; the marks follow when the app confirms them.
      if (mark.advance) usePhotos.getState().move(1, false);
      await run(() => commands.photosMark(ids, change));
    },

    markIds: async (ids, change) => {
      if (ids.length > 0) await run(() => commands.photosMark(ids, change));
    },

    say: (text) => set((s) => ({ message: text, messageKey: s.messageKey + 1 })),

    undo: () => run(() => commands.marksUndo()),
    redo: () => run(() => commands.marksRedo()),

    reset: () => {
      if (get().undoLabel || get().redoLabel || get().message) {
        set({ message: null, undoLabel: null, redoLabel: null });
      }
    },
  };
});

/**
 * Applies mark changes to the photo list, whoever made them, and reports sidecars that could not
 * be written. Returns the unsubscribe.
 */
export async function followMarks(notice: (text: string) => void): Promise<() => void> {
  if (!inApp) return () => {};
  const stopMarks = await events.marksChangedEvent.listen((e) => {
    usePhotos.getState().applyMarks(e.payload);
    // Claude Code made it: say so, and Undo now undoes that.
    const note = e.payload.note;
    if (note && e.payload.project === usePhotos.getState().project) {
      useMarks.setState((s) => ({
        message: claudeSaid(note.message),
        messageKey: s.messageKey + 1,
        undoLabel: note.undo,
        redoLabel: note.redo,
      }));
    }
  });
  const stopProblems = await events.sidecarProblemEvent.listen((e) => {
    const { failed, message } = e.payload;
    const count = failed === 1 ? "1 XMP sidecar" : `${failed} XMP sidecars`;
    notice(`${count} could not be written (marks are saved in the project). ${message}`);
  });
  return () => {
    stopMarks();
    stopProblems();
  };
}
