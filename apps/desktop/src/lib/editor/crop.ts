/**
 * Cropping a photo in its frame: pan, zoom, fit and fill. A crop is the photo's centre (0–1
 * across and down) and a zoom (1 = just fills the frame, below 1 the whole photo shows). Only
 * the photo's shape matters (`aspect` = width ÷ height), as in `photoPlacement`.
 */

import { type Placement, photoPlacement } from "@pixalbum/renderer";

export interface Crop {
  cx: number;
  cy: number;
  zoom: number;
}

/** The model's limits on zoom. */
export const MIN_ZOOM = 0.1;
export const MAX_ZOOM = 20;

const clamp = (v: number, lo: number, hi: number) => Math.min(Math.max(v, lo), hi);

/** The crop as numbers, with the model's defaults for missing fields. */
export function cropOf(c: { cx: number | null; cy: number | null; zoom: number | null }): Crop {
  return { cx: c.cx ?? 0.5, cy: c.cy ?? 0.5, zoom: c.zoom ?? 1 };
}

/** Where the photo lands in a `fw` × `fh` frame, in the frame's millimetres. */
export function placement(aspect: number, fw: number, fh: number, crop: Crop): Placement {
  return photoPlacement(aspect, 1, fw, fh, crop);
}

/** The zoom at which the whole photo just fits in the frame. */
export function fitZoom(aspect: number, fw: number, fh: number): number {
  if (!(aspect > 0 && fw > 0 && fh > 0)) return 1;
  const across = fw / aspect;
  const down = fh;
  return Math.min(across, down) / Math.max(across, down);
}

/**
 * The crop kept within what the frame can show: zoom within the model's limits, and the
 * centre no further out than where the photo's edge meets the frame's (the middle when the
 * photo is narrower than the frame).
 */
export function clampCrop(crop: Crop, aspect: number, fw: number, fh: number): Crop {
  const zoom = clamp(crop.zoom, MIN_ZOOM, MAX_ZOOM);
  const p = placement(aspect, fw, fh, { ...crop, zoom });
  const centre = (c: number, frame: number, size: number) => {
    if (size <= frame) return 0.5;
    const half = frame / 2 / size;
    return clamp(c, half, 1 - half);
  };
  return { cx: centre(crop.cx, fw, p.w), cy: centre(crop.cy, fh, p.h), zoom };
}

/** The crop after dragging the photo by `dx`, `dy` millimetres in the frame's own directions. */
export function panCrop(
  crop: Crop,
  aspect: number,
  fw: number,
  fh: number,
  dx: number,
  dy: number,
): Crop {
  const p = placement(aspect, fw, fh, crop);
  const next = { ...crop, cx: crop.cx - dx / p.w, cy: crop.cy - dy / p.h };
  return clampCrop(next, aspect, fw, fh);
}

/**
 * The crop zoomed by `factor`, keeping the same part of the photo in the middle. Zooming out
 * stops where the whole photo fits (or where it already was, if smaller).
 */
export function zoomCrop(crop: Crop, aspect: number, fw: number, fh: number, factor: number): Crop {
  const least = Math.min(fitZoom(aspect, fw, fh), crop.zoom);
  const zoom = clamp(crop.zoom * factor, least, MAX_ZOOM);
  return clampCrop({ ...crop, zoom }, aspect, fw, fh);
}

/** The whole photo in the frame, with empty bands where the shapes differ. */
export function fitCrop(aspect: number, fw: number, fh: number): Crop {
  return { cx: 0.5, cy: 0.5, zoom: fitZoom(aspect, fw, fh) };
}

/** The photo just filling the frame, centred. */
export function fillCrop(): Crop {
  return { cx: 0.5, cy: 0.5, zoom: 1 };
}
