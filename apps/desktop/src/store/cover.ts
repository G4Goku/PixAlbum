/**
 * The album's cover from the editor: add one (seeded with the album's name in the style's
 * title font), open it, change the lab's sizes, remove it. Each change is one undo step; the
 * cover's elements change through the element edits like any spread's.
 */

import { type CoverSpec, commands } from "@pixalbum/bindings";
import { useAlbum } from "./album";
import { useEditor } from "./editor";

/** Opens the cover in the editor, if the album has one. */
export function openCover(): void {
  const id = useAlbum.getState().view?.album.cover?.spread.id;
  if (id !== undefined) useEditor.getState().openSpread(id);
}

/** Gives the open album a cover and opens it. */
export async function addCover(): Promise<void> {
  if (useAlbum.getState().view?.album.cover) {
    openCover();
    return;
  }
  if (await useAlbum.getState().run(() => commands.albumAddCover())) openCover();
}

export async function removeCover(): Promise<void> {
  if (!useAlbum.getState().view?.album.cover) return;
  await useAlbum.getState().edit([{ op: "removeCover" }]);
}

/** New lab sizes (paper, spine, wrap, joint, overhang, boards). */
export async function setCoverSpec(spec: CoverSpec): Promise<void> {
  await useAlbum.getState().edit([{ op: "setCoverSpec", spec }]);
}
