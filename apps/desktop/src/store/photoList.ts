/**
 * The project's photos for the spread editor's Photos panel: every photo by capture time, with
 * its shape and pick flag, kept in step with imports, marks and new previews.
 */

import { commands, events } from "@pixalbum/bindings";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { useProject } from "./project";

interface PhotoListState {
  project: string | null;
  ids: number[];
  /** Upright width ÷ height. */
  aspect: ReadonlyMap<number, number>;
  /** -1 reject, 0 none, 1 pick. */
  flag: ReadonlyMap<number, number>;
  /** Changes when a photo's thumbnail is remade, so its image loads again. */
  version: ReadonlyMap<number, number>;
  error: string | null;
  load: () => Promise<void>;
}

let request = 0;

export const usePhotoList = create<PhotoListState>()((set, get) => ({
  project: null,
  ids: [],
  aspect: new Map(),
  flag: new Map(),
  version: new Map(),
  error: null,
  load: async () => {
    const project = useProject.getState().current?.path ?? null;
    if (!inApp || !project) {
      set({ project, ids: [], aspect: new Map(), flag: new Map() });
      return;
    }
    const mine = ++request;
    try {
      const list = await commands.photosList("", "time", false);
      if (mine !== request) return;
      const aspect = new Map<number, number>();
      const flag = new Map<number, number>();
      const version = new Map<number, number>(get().project === project ? get().version : []);
      list.ids.forEach((id, i) => {
        aspect.set(id, (list.aspect[i] ?? 1500) / 1000);
        flag.set(id, list.flag[i] ?? 0);
        version.set(id, Math.max(version.get(id) ?? 0, list.state[i] ?? 0));
      });
      set({ project, ids: list.ids, aspect, flag, version, error: null });
    } catch (err) {
      if (mine === request) set({ error: errorMessage(err) });
    }
  },
}));

/** A photo's shape (width ÷ height); 1.5 until the list knows it. */
export function aspectOf(id: number): number {
  return usePhotoList.getState().aspect.get(id) ?? 1.5;
}

/** Follows imports, marks and previews while the editor is open. Returns the unsubscribe. */
export async function followPhotoList(): Promise<() => void> {
  if (!inApp) return () => {};
  const mine = (project: string) => project === usePhotoList.getState().project;
  let timer: ReturnType<typeof setTimeout> | null = null;
  const stops = await Promise.all([
    events.libraryChangedEvent.listen((e) => {
      if (!mine(e.payload.project) || timer) return;
      timer = setTimeout(() => {
        timer = null;
        void usePhotoList.getState().load();
      }, 600);
    }),
    events.marksChangedEvent.listen((e) => {
      if (!mine(e.payload.project)) return;
      const flag = new Map(usePhotoList.getState().flag);
      e.payload.ids.forEach((id, i) => {
        if (flag.has(id)) flag.set(id, e.payload.flag[i] ?? 0);
      });
      usePhotoList.setState({ flag });
    }),
    events.previewsReadyEvent.listen((e) => {
      if (!mine(e.payload.project)) return;
      const version = new Map(usePhotoList.getState().version);
      for (const id of e.payload.ids) version.set(id, (version.get(id) ?? 0) + 1);
      usePhotoList.setState({ version });
    }),
  ]);
  return () => {
    if (timer) clearTimeout(timer);
    for (const stop of stops) stop();
  };
}
