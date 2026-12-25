import { commands, events } from "@pixalbum/bindings";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { create } from "zustand";
import { errorMessage, inApp } from "../lib/app";
import { usePhotos } from "./photos";
import { useProject } from "./project";
import { useUi } from "./ui";

interface LibraryState {
  /** Why the last import could not start. Progress and the result show in the status bar. */
  importError: string | null;
  /** Shows the folder picker, then imports the chosen folders into the open project. */
  pickAndImport: () => Promise<void>;
  importPaths: (paths: string[]) => Promise<void>;
  clearImportError: () => void;
}

export const useLibrary = create<LibraryState>()((set, get) => ({
  importError: null,

  pickAndImport: async () => {
    if (!inApp) {
      set({ importError: "Importing photos needs the PixAlbum desktop app." });
      return;
    }
    const picked = await openDialog({
      directory: true,
      multiple: true,
      title: "Choose folders to import",
    });
    if (picked === null) return;
    await get().importPaths(Array.isArray(picked) ? picked : [picked]);
  },

  importPaths: async (paths) => {
    set({ importError: null });
    try {
      await commands.importStart(paths, useUi.getState().importSubfolders);
    } catch (err) {
      set({ importError: errorMessage(err) });
    }
  },

  clearImportError: () => set({ importError: null }),
}));

/** Keeps the photo count and the photo list in step with imports. Returns the unsubscribe. */
export async function followLibrary(): Promise<() => void> {
  if (!inApp) return () => {};
  return events.libraryChangedEvent.listen((e) => {
    useProject.getState().setPhotoCount(e.payload.project, e.payload.photoCount);
    usePhotos.getState().libraryChanged(e.payload.project);
  });
}

/** Swaps stand-in thumbnails for real ones as previews are made, and brings in the photo
 * checks made from them. Returns the unsubscribe. */
export async function followPreviews(): Promise<() => void> {
  if (!inApp) return () => {};
  const stopPreviews = await events.previewsReadyEvent.listen((e) =>
    usePhotos.getState().previewsReady(e.payload.project, e.payload.ids),
  );
  const stopChecks = await events.analysisChangedEvent.listen((e) =>
    usePhotos.getState().analysisChanged(e.payload.project),
  );
  return () => {
    stopPreviews();
    stopChecks();
  };
}
