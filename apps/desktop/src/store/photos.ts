import {
  commands,
  type MarksChangedEvent,
  type PhotoColumns,
  type PhotoSort,
} from "@pixalbum/bindings";
import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";
import { errorMessage, inApp } from "../lib/app";
import { buildFilter, type FilterChips, NO_CHIPS } from "../lib/filter";
import { THUMB_DEFAULT, THUMB_MAX, THUMB_MIN } from "../lib/grid";
import {
  type ClickMods,
  clickSelect,
  EMPTY_SELECTION,
  jumpTo,
  keepListedFollowing,
  moveFocus,
  type Selection,
  selectAll,
  selectedInOrder,
} from "../lib/selection";

export type LibraryView = "grid" | "loupe" | "compare";

/** The most photos compare shows side by side. */
export const COMPARE_MAX = 4;

interface PhotosState {
  /** The project the list belongs to. */
  project: string | null;
  /** The listed photos; null until the first list arrives. */
  list: PhotoColumns | null;
  /** Photo id → position in `list`. */
  index: ReadonlyMap<number, number>;
  /** Why the filter could not be applied; the previous list stays on screen. */
  error: string | null;
  sort: PhotoSort;
  descending: boolean;
  chips: FilterChips;
  /** Filter text typed by the person, applied with the chips. */
  typed: string;
  /** The Cull page's bucket, as a filter the chips and typed text narrow; "" in the Library. */
  scope: string;
  selection: Selection;
  view: LibraryView;
  /** Photos in compare, fixed when compare opens. */
  compare: readonly number[];
  /** Target thumbnail edge in px; the grid stretches it to fill each row. */
  thumbSize: number;
  /** Columns the grid shows now, so Up and Down move by a row. */
  columns: number;
  infoOpen: boolean;
  /** Bumped when photos already shown get their images made again (their cached files were
   * deleted), so images that failed to load try again. */
  remade: number;

  openProject: (path: string) => void;
  refresh: () => Promise<void>;
  setSort: (sort: PhotoSort, descending: boolean) => void;
  setChips: (chips: FilterChips) => void;
  setTyped: (typed: string) => void;
  /** Sets the page's scope (see `scope`) and lists again when it changed. */
  setScope: (scope: string) => void;
  clearFilter: () => void;
  click: (id: number, mods: ClickMods) => void;
  move: (delta: number, extend: boolean) => void;
  jump: (id: number, extend: boolean) => void;
  selectAll: () => void;
  /** Selects these photos in the grid, clearing the filter first if it hides any. Returns how
   * many are selected. */
  selectIds: (ids: readonly number[]) => Promise<number>;
  clearSelection: () => void;
  setView: (view: LibraryView) => void;
  /** Opens compare with the selection, or the focused photo and the next one. */
  openCompare: () => void;
  /** Puts the keyboard on one of the compared photos. */
  focusInCompare: (id: number) => void;
  /** Moves the keyboard to the previous or next compared photo. */
  stepCompare: (delta: number) => void;
  setThumbSize: (px: number) => void;
  setColumns: (columns: number) => void;
  toggleInfo: () => void;
  previewsReady: (project: string, ids: readonly number[]) => void;
  libraryChanged: (project: string) => void;
  /** The photo checks changed: list again for the new scores and issues. */
  analysisChanged: (project: string) => void;
  /** Marks changed (here, by undo, or through MCP): update the list, and list again when the
   * filter or the sort order depends on marks. */
  applyMarks: (e: MarksChangedEvent) => void;
}

const ids = (s: PhotosState) => s.list?.ids ?? [];
let request = 0;
let refreshTimer: ReturnType<typeof setTimeout> | null = null;

/** Lists again after `ms`, unless a refresh is already waiting. */
function refreshSoon(refresh: () => Promise<void>, ms: number) {
  if (refreshTimer !== null) return;
  refreshTimer = setTimeout(() => {
    refreshTimer = null;
    void refresh();
  }, ms);
}

export const usePhotos = create<PhotosState>()(
  persist(
    (set, get) => ({
      project: null,
      list: null,
      index: new Map(),
      error: null,
      sort: "time",
      descending: false,
      chips: NO_CHIPS,
      typed: "",
      scope: "",
      selection: EMPTY_SELECTION,
      view: "grid",
      compare: [],
      thumbSize: THUMB_DEFAULT,
      columns: 1,
      infoOpen: true,
      remade: 0,

      openProject: (path) => {
        if (get().project !== path) {
          request += 1;
          set({
            project: path,
            list: null,
            index: new Map(),
            error: null,
            chips: NO_CHIPS,
            typed: "",
            selection: EMPTY_SELECTION,
            view: "grid",
            compare: [],
          });
        }
        void get().refresh();
      },

      refresh: async () => {
        const { project, sort, descending, chips, typed, scope } = get();
        if (!project || !inApp) return;
        const mine = ++request;
        try {
          const list = await commands.photosList(
            buildFilter(chips, typed, scope),
            sort,
            descending,
          );
          if (mine !== request) return;
          const index = new Map(list.ids.map((id, i) => [id, i]));
          const listed = new Set(list.ids);
          set((s) => ({
            list,
            index,
            error: null,
            selection: keepListedFollowing(s.selection, s.list?.ids ?? [], listed),
            compare: s.compare.filter((id) => listed.has(id)),
          }));
        } catch (err) {
          if (mine === request) set({ error: errorMessage(err) });
        }
      },

      setSort: (sort, descending) => {
        set({ sort, descending });
        void get().refresh();
      },
      setChips: (chips) => {
        set({ chips });
        void get().refresh();
      },
      setTyped: (typed) => {
        if (typed === get().typed) return;
        set({ typed });
        void get().refresh();
      },

      setScope: (scope) => {
        if (scope === get().scope) return;
        set({ scope });
        void get().refresh();
      },

      clearFilter: () => {
        set({ chips: NO_CHIPS, typed: "" });
        void get().refresh();
      },

      click: (id, mods) => set((s) => ({ selection: clickSelect(s.selection, ids(s), id, mods) })),
      move: (delta, extend) =>
        set((s) => ({ selection: moveFocus(s.selection, ids(s), delta, extend) })),
      jump: (id, extend) => set((s) => ({ selection: jumpTo(s.selection, ids(s), id, extend) })),
      selectAll: () => set((s) => ({ selection: selectAll(ids(s)) })),
      selectIds: async (wanted) => {
        const s = get();
        if (wanted.some((id) => !s.index.has(id)) && buildFilter(s.chips, s.typed) !== "") {
          set({ chips: NO_CHIPS, typed: "" });
          await get().refresh();
        }
        const { index } = get();
        const listed = wanted.filter((id) => index.has(id));
        const first = listed[0] ?? null;
        set({ selection: { ids: new Set(listed), focus: first, anchor: first }, view: "grid" });
        return listed.length;
      },
      clearSelection: () =>
        set((s) => ({ selection: { ...EMPTY_SELECTION, focus: s.selection.focus } })),

      setView: (view) => {
        const s = get();
        if (view !== "grid" && s.selection.focus === null) {
          const first = ids(s)[0];
          if (first === undefined) return;
          set({ selection: jumpTo(s.selection, ids(s), first, false) });
        }
        set({ view });
      },

      openCompare: () => {
        const s = get();
        const order = ids(s);
        let picked = selectedInOrder(s.selection, order).slice(0, COMPARE_MAX);
        if (picked.length < 2) {
          const at = s.selection.focus === null ? 0 : (s.index.get(s.selection.focus) ?? 0);
          picked = order.slice(at, at + 2);
          if (picked.length < 2) picked = order.slice(-2);
        }
        if (picked.length < 2) return;
        const focus =
          s.selection.focus !== null && picked.includes(s.selection.focus)
            ? s.selection.focus
            : (picked[0] as number);
        set({ compare: picked, view: "compare", selection: { ...s.selection, focus } });
      },

      focusInCompare: (id) => set((s) => ({ selection: { ...s.selection, focus: id } })),
      stepCompare: (delta) => {
        const { compare, selection } = get();
        if (compare.length === 0) return;
        const at = selection.focus === null ? -1 : compare.indexOf(selection.focus);
        const next = (at + delta + compare.length) % compare.length;
        get().focusInCompare(compare[next] as number);
      },

      setThumbSize: (px) =>
        set({ thumbSize: Math.round(Math.min(THUMB_MAX, Math.max(THUMB_MIN, px))) }),
      setColumns: (columns) => {
        if (columns !== get().columns) set({ columns });
      },
      toggleInfo: () => set((s) => ({ infoOpen: !s.infoOpen })),

      previewsReady: (project, ready) => {
        const { list, index } = get();
        if (project !== get().project || !list) return;
        const state = list.state.slice();
        let changed = false;
        let again = false;
        for (const id of ready) {
          const i = index.get(id);
          if (i === undefined) continue;
          if (state[i] === 3) again = true;
          else {
            state[i] = 3;
            changed = true;
          }
        }
        if (changed) set({ list: { ...list, state } });
        if (again) set((s) => ({ remade: s.remade + 1 }));
      },

      analysisChanged: (project) => {
        if (project === get().project) refreshSoon(get().refresh, 600);
      },

      /** New photos during an import: list again at most every 600 ms. */
      libraryChanged: (project) => {
        if (project === get().project) refreshSoon(get().refresh, 600);
      },

      applyMarks: (e) => {
        const { list, index, project, chips, typed, scope, sort } = get();
        if (e.project !== project || !list) return;
        const rating = list.rating.slice();
        const flag = list.flag.slice();
        const label = list.label.slice();
        e.ids.forEach((id, k) => {
          const i = index.get(id);
          if (i === undefined) return;
          rating[i] = e.rating[k] ?? 0;
          flag[i] = e.flag[k] ?? 0;
          label[i] = e.label[k] ?? 0;
        });
        set({ list: { ...list, rating, flag, label } });
        // Photos may now leave the filter or move in a rating sort.
        if (buildFilter(chips, typed, scope) !== "" || sort === "rating") {
          refreshSoon(get().refresh, 150);
        }
      },
    }),
    {
      name: "pixalbum.photos",
      storage: createJSONStorage(() => localStorage),
      partialize: (s) => ({
        sort: s.sort,
        descending: s.descending,
        thumbSize: s.thumbSize,
        infoOpen: s.infoOpen,
      }),
    },
  ),
);
