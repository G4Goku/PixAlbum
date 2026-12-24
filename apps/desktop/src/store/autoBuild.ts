/**
 * Auto Build: the form, the blueprints to pick from, and a preview of what the build makes,
 * refreshed shortly after each change. A preview and its build use the same seed, so the album
 * comes out as previewed. Building is one undo step.
 */

import {
  type BlueprintItem,
  type BuildPreview_Serialize as BuildPreview,
  commands,
  type NewAlbum_Deserialize as NewAlbum,
} from "@pixalbum/bindings";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import {
  type BuildForm,
  blueprintFor,
  currentTitle,
  defaultForm,
  formProblem,
  newSeed,
  toChoice,
} from "../lib/autoBuild";
import { useAlbum } from "./album";

const PREVIEW_DELAY_MS = 250;

/** What the build is for: the open album, or the New album wizard's draft. */
export type BuildTarget = { kind: "album" } | { kind: "draft"; spec: NewAlbum };

interface AutoBuildState {
  target: BuildTarget;
  form: BuildForm;
  blueprints: BlueprintItem[];
  preview: BuildPreview | null;
  /** Why there is no preview: a problem with the form or the build's refusal. */
  problem: string | null;
  previewing: boolean;
  /** The title when no names are typed: the album's title spread text, else its name. */
  fallback: string;
  /** Starts a fresh form for `target`, with the event's blueprint and a new seed. */
  start: (target: BuildTarget, event: string | null) => Promise<void>;
  /** For the wizard: the draft changed (size, style or name). */
  retarget: (target: BuildTarget) => void;
  change: (patch: Partial<BuildForm>) => void;
  /** Builds the open album; returns whether it changed. */
  build: () => Promise<boolean>;
}

let timer: ReturnType<typeof setTimeout> | undefined;
/** Counts preview requests, so a late answer to an older one is dropped. */
let asked = 0;

function blueprintOf(s: { form: BuildForm; blueprints: BlueprintItem[] }) {
  return s.blueprints.find((b) => b.id === s.form.blueprint) ?? null;
}

/** What the album holds now: its name, and its title spread's text if it has one. */
function current(target: BuildTarget): {
  name: string;
  title: { title: string; subtitle: string } | null;
} {
  if (target.kind === "draft") return { name: target.spec.name, title: null };
  const album = useAlbum.getState().view?.album;
  return { name: album?.name ?? "", title: album ? currentTitle(album) : null };
}

/** The title when no names are typed: the one the album has, else its name. */
function fallbackTitle(target: BuildTarget): string {
  const now = current(target);
  return now.title?.title ?? now.name;
}

export const useAutoBuild = create<AutoBuildState>()((set, get) => {
  const choice = () => {
    const s = get();
    return toChoice(s.form, blueprintOf(s), s.fallback, s.preview?.firstDay ?? null);
  };

  async function refresh() {
    const s = get();
    const problem = formProblem(s.form);
    if (problem) {
      set({ problem, preview: null, previewing: false });
      return;
    }
    if (!inApp) return;
    const ask = ++asked;
    set({ previewing: true });
    try {
      const spec = s.target.kind === "draft" ? s.target.spec : null;
      const preview = await commands.albumBuildPreview(choice(), spec);
      if (ask === asked) set({ preview, problem: null, previewing: false });
    } catch (err) {
      if (ask === asked) set({ preview: null, problem: errorMessage(err), previewing: false });
    }
  }

  function later() {
    clearTimeout(timer);
    timer = setTimeout(() => void refresh(), PREVIEW_DELAY_MS);
  }

  return {
    target: { kind: "album" },
    form: defaultForm(null, 0),
    blueprints: [],
    preview: null,
    problem: null,
    previewing: false,
    fallback: "",

    start: async (target, event) => {
      let blueprints = get().blueprints;
      if (inApp && blueprints.length === 0) {
        blueprints = await commands.buildBlueprints().catch(() => []);
      }
      set({
        target,
        fallback: fallbackTitle(target),
        blueprints,
        form: {
          ...defaultForm(blueprintFor(event, blueprints), newSeed()),
          // A rebuild keeps the line under the title unless it is changed.
          subtitle: current(target).title?.subtitle ?? null,
        },
        preview: null,
        problem: null,
      });
      clearTimeout(timer);
      await refresh();
    },

    retarget: (target) => {
      set({ target, fallback: fallbackTitle(target) });
      later();
    },

    change: (patch) => {
      set((s) => ({ form: { ...s.form, ...patch } }));
      later();
    },

    build: async () => {
      if (formProblem(get().form)) return false;
      clearTimeout(timer);
      const c = choice();
      return useAlbum.getState().run(() => commands.albumBuild(c));
    },
  };
});
