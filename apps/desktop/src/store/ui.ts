import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";

/** The album workflow, in order. The sidebar draws these as one connected path. */
export const PAGE_IDS = ["library", "cull", "design", "export"] as const;
export type PageId = (typeof PAGE_IDS)[number];
export type Density = "comfortable" | "compact";

interface UiState {
  page: PageId;
  paletteOpen: boolean;
  settingsOpen: boolean;
  density: Density;
  /** The "Include subfolders" box next to the import button. */
  importSubfolders: boolean;
  goTo: (page: PageId) => void;
  setPaletteOpen: (open: boolean) => void;
  setSettingsOpen: (open: boolean) => void;
  setDensity: (density: Density) => void;
  setImportSubfolders: (on: boolean) => void;
}

export const useUi = create<UiState>()(
  persist(
    (set) => ({
      page: "library",
      paletteOpen: false,
      settingsOpen: false,
      density: "comfortable",
      importSubfolders: true,
      goTo: (page) => set({ page, paletteOpen: false }),
      setPaletteOpen: (paletteOpen) => set({ paletteOpen }),
      setSettingsOpen: (settingsOpen) => set({ settingsOpen, paletteOpen: false }),
      setDensity: (density) => set({ density }),
      setImportSubfolders: (importSubfolders) => set({ importSubfolders }),
    }),
    {
      name: "pixalbum.ui",
      storage: createJSONStorage(() => localStorage),
      partialize: (s) => ({
        page: s.page,
        density: s.density,
        importSubfolders: s.importSubfolders,
      }),
    },
  ),
);
