/**
 * Photos in the open spread's frames: place one from the Photos panel, drop one on empty space
 * for a new frame, swap or move a photo between frames, fit, fill or take a photo out. Each is
 * one undo step.
 */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { pageBoxes } from "../lib/editor/align";
import { fillCrop, fitCrop } from "../lib/editor/crop";
import type { Pt } from "../lib/editor/geometry";
import { rectOf } from "../lib/editor/geometry";
import { spreadGuides } from "../lib/editor/guides";
import {
  frameAt,
  frameFor,
  isPhotoFrame,
  type PhotoElement,
  swapPhotos,
  withoutPhoto,
  withPhoto,
} from "../lib/editor/photos";
import { useAlbum } from "./album";
import { addElements, commitElements, selectedElements, shownElements } from "./elements";
import { aspectOf } from "./photoList";

/** Saves `changed` in place of the same elements of the shown spread. */
async function save(changed: readonly Element[], label: string): Promise<void> {
  const byId = new Map(changed.map((e) => [e.id, e]));
  await commitElements(
    shownElements().map((e) => byId.get(e.id) ?? e),
    label,
  );
}

const count = (n: number, one: string, many: string) => (n === 1 ? one : `${n} ${many}`);

/** Puts the photo in the frame, replacing any photo there. */
export async function placePhoto(photoId: number, frame: PhotoElement): Promise<void> {
  if (frame.locked || frame.photo?.id === photoId) return;
  const label = frame.photo ? "Replaced the photo" : "Placed the photo";
  await save([withPhoto(frame, photoId)], label);
}

/** The one selected photo frame that can take a photo, if exactly one is selected. */
export function selectedFrame(): PhotoElement | null {
  const chosen = selectedElements();
  const only = chosen.length === 1 ? chosen[0] : undefined;
  return only && isPhotoFrame(only) && !only.locked ? only : null;
}

/**
 * A photo let go at `at` (mm; `tol` widens the target), from the Photos panel (`from` null) or
 * from frame `from`. From the panel it fills the frame under it, or gets a new frame on empty
 * space. From a frame it swaps with the photo in the frame under it, or moves into an empty one.
 */
export async function dropPhoto(
  photoId: number,
  from: number | null,
  at: Pt,
  tol: number,
): Promise<void> {
  const shown = shownElements();
  const target = frameAt(shown, at, tol);
  if (from === null) {
    if (target) return placePhoto(photoId, target);
    const preset = useAlbum.getState().view?.album.preset;
    if (!preset) return;
    const pages = pageBoxes(spreadGuides(preset));
    await addElements([frameFor(photoId, aspectOf(photoId), at, pages)], "Added a photo frame");
    return;
  }
  const source = shown.find((e) => e.id === from);
  if (!target || !source || !isPhotoFrame(source) || target.id === source.id) return;
  if (target.photo) {
    await save(swapPhotos(source, target), "Swapped the photos");
  } else {
    const [emptied, filled] = swapPhotos(source, target);
    await save([withoutPhoto(emptied), filled], "Moved the photo");
  }
}

/** The selected frames that hold a photo and can change. */
function filledSelection(): PhotoElement[] {
  return selectedElements().filter(
    (e): e is PhotoElement => isPhotoFrame(e) && e.photo !== null && !e.locked,
  );
}

/** Shows each selected photo whole, with bands where the shapes differ. */
export async function fitSelected(): Promise<void> {
  const frames = filledSelection();
  if (frames.length === 0) return;
  const fitted = frames.map((f) => {
    const r = rectOf(f);
    return { ...f, crop: fitCrop(aspectOf(f.photo?.id ?? 0), r.w, r.h) };
  });
  await save(fitted, `Fitted ${count(frames.length, "the photo", "photos")}`);
}

/** Lets each selected photo fill its frame, centred. */
export async function fillSelected(): Promise<void> {
  const frames = filledSelection();
  if (frames.length === 0) return;
  const filled = frames.map((f) => ({ ...f, crop: fillCrop() }));
  await save(filled, `Filled ${count(frames.length, "the frame", "frames")}`);
}

/** Empties the selected frames, keeping the frames. */
export async function removeSelectedPhotos(): Promise<void> {
  const frames = filledSelection();
  if (frames.length === 0) return;
  await save(frames.map(withoutPhoto), `Took ${count(frames.length, "the photo", "photos")} out`);
}
