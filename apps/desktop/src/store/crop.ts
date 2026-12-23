/**
 * Crop mode: one frame's photo is moved and zoomed inside the frame. Changes show at once and
 * save as one undo step when the drag ends, the slider is let go, or the wheel rests.
 */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { create } from "zustand";
import { type Crop, clampCrop, cropOf, zoomCrop } from "../lib/editor/crop";
import { rectOf } from "../lib/editor/geometry";
import { isPhotoFrame, type PhotoElement } from "../lib/editor/photos";
import { useAlbum } from "./album";
import { useEditor } from "./editor";
import { commitElements, openSpread, shownElements, useElements } from "./elements";
import { aspectOf } from "./photoList";

/** How long the wheel rests before a zoom is saved, in milliseconds. */
const WHEEL_REST = 400;
/** Crop zoom change per wheel pixel. */
const WHEEL_ZOOM = 0.002;

/** The frame in crop mode. */
export const useCrop = create<{ frame: number | null }>()(() => ({ frame: null }));

interface Session {
  base: Element[];
  frame: PhotoElement;
  label: string;
}

let session: Session | null = null;
let rest: ReturnType<typeof setTimeout> | null = null;

/** The frame in crop mode as shown (with a change under way), if it still holds a photo. */
export function croppedFrame(): PhotoElement | null {
  const id = useCrop.getState().frame;
  const e = shownElements().find((el) => el.id === id);
  return e && isPhotoFrame(e) && e.photo ? e : null;
}

/** The frame's photo shape and size, for the crop helpers. */
export function cropGeometry(frame: PhotoElement): { aspect: number; w: number; h: number } {
  const r = rectOf(frame);
  return { aspect: aspectOf(frame.photo?.id ?? 0), w: r.w, h: r.h };
}

export function startCrop(id: number): void {
  if (useCrop.getState().frame === id) return;
  void endCrop();
  useElements.getState().select([id]);
  useCrop.setState({ frame: id });
}

export async function endCrop(): Promise<void> {
  useCrop.setState({ frame: null });
  await saveCrop();
}

/** Shows `frame` with `crop` in place of its own until `saveCrop`. */
export function showCrop(frame: PhotoElement, crop: Crop, label: string): void {
  if (!session || session.frame.id !== frame.id) {
    session = { base: shownElements(), frame, label };
  }
  session.label = label;
  const changed = { ...session.frame, crop };
  useElements.getState().setPreview(session.base.map((e) => (e.id === frame.id ? changed : e)));
}

/** Saves the crop change under way, if any, as one undo step. */
export async function saveCrop(): Promise<void> {
  if (rest) clearTimeout(rest);
  rest = null;
  const s = session;
  session = null;
  const preview = useElements.getState().preview;
  if (s && preview) await commitElements(preview, s.label);
}

/** Drops the crop change under way. */
export function cancelCrop(): void {
  if (rest) clearTimeout(rest);
  rest = null;
  if (session) useElements.getState().setPreview(null);
  session = null;
}

/** Zooms the photo in crop mode by a wheel movement; saves when the wheel rests. */
export function wheelCrop(dy: number): void {
  const frame = croppedFrame();
  if (!frame || frame.locked) return;
  const { aspect, w, h } = cropGeometry(frame);
  const next = zoomCrop(cropOf(frame.crop), aspect, w, h, Math.exp(-dy * WHEEL_ZOOM));
  showCrop(frame, next, "Zoomed the photo");
  if (rest) clearTimeout(rest);
  rest = setTimeout(() => void saveCrop(), WHEEL_REST);
}

/** Sets the zoom of the one selected photo (the Photo panel's slider); `saveCrop` keeps it. */
export function setCropZoom(frame: PhotoElement, zoom: number): void {
  const { aspect, w, h } = cropGeometry(frame);
  const current = cropOf(frame.crop);
  showCrop(frame, clampCrop({ ...current, zoom }, aspect, w, h), "Zoomed the photo");
}

// Crop mode ends with its spread, or when its frame goes away or loses its photo.
useEditor.subscribe((s, prev) => {
  if (s.spreadId !== prev.spreadId && useCrop.getState().frame !== null) {
    session = null;
    useCrop.setState({ frame: null });
  }
});
useAlbum.subscribe((s, prev) => {
  if (s.view === prev.view || useCrop.getState().frame === null) return;
  const id = useCrop.getState().frame;
  const e = openSpread()?.elements.find((el) => el.id === id);
  if (!e || !isPhotoFrame(e) || !e.photo) useCrop.setState({ frame: null });
});
