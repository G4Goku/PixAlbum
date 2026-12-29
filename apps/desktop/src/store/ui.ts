import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";

/** The album workflow, in order. The sidebar draws these as one connected path. */
export const PAGE_IDS = ["library", "cull", "design", "export"] as const;
export type PageId = (typeof PAGE_IDS)[number];
export type Density = "comfortable" | "compact";
/** Dialogs the Library opens over the photos. */
export type LibraryDialog = "cameras" | "names" | "contact";

interface UiState {
  page: PageId;
  paletteOpen: boolean;
  settingsOpen: boolean;
  helpOpen: boolean;
  libraryDialog: LibraryDialog | null;
  density: Density;
  /** The "Include subfolders" box next to the import button. */
  importSubfolders: boolean;
  goTo: (page: PageId) => void;
  setPaletteOpen: (open: boolean) => void;
  setSettingsOpen: (open: boolean) => void;
  setHelpOpen: (open: boolean) => void;
  setLibraryDialog: (dialog: LibraryDialog | null) => void;
  setDensity: (density: Density) => void;
  setImportSubfolders: (on: boolean) => void;
}

export const useUi = create<UiState>()(
  persist(
    (set) => ({
      page: "library",
      paletteOpen: false,
      settingsOpen: false,
      helpOpen: false,
      libraryDialog: null,
      density: "comfortable",
      importSubfolders: true,
      goTo: (page) => set({ page, paletteOpen: false }),
      setPaletteOpen: (paletteOpen) => set({ paletteOpen }),
      setSettingsOpen: (settingsOpen) => set({ settingsOpen, paletteOpen: false }),
      setHelpOpen: (helpOpen) => set({ helpOpen, paletteOpen: false }),
      setLibraryDialog: (libraryDialog) => set({ libraryDialog, paletteOpen: false }),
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
