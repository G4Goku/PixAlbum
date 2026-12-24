import { events } from "@pixalbum/bindings";
import { inApp } from "../lib/app";
import { useAlbum } from "./album";
import { useProject } from "./project";

/**
 * Follows the album saver, so the Design page can say "Saved", and Claude Code's album changes,
 * so they show at once. Returns the unsubscribe.
 */
export async function followAlbums(): Promise<() => void> {
  if (!inApp) return () => {};
  const stopSaved = await events.albumSavedEvent.listen((e) => {
    const { id, revision, problem } = e.payload;
    useAlbum.getState().applySaved(id, revision, problem ?? null);
  });
  const stopClaude = await events.albumChangedEvent.listen((e) => {
    const { project, view, opened } = e.payload;
    if (project === useProject.getState().current?.path) {
      useAlbum.getState().applyClaude(view, opened);
    }
  });
  return () => {
    stopSaved();
    stopClaude();
  };
}
