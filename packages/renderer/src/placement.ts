/**
 * Where a photo lands inside its frame. Mirrors `crates/album-render/src/placement.rs`; both
 * are tested against `fixtures/render/crop-cases.json`.
 */

export interface CropLike {
  cx: number | null;
  cy: number | null;
  zoom: number | null;
}

/** The photo's rectangle in the frame's own millimetres (origin at its top-left). */
export interface Placement {
  x: number;
  y: number;
  w: number;
  h: number;
}

/**
 * Scales the photo so it just fills the frame, times `crop.zoom`, then puts the crop centre in
 * the middle of the frame, but never so far that the frame shows past the photo's edge. Along
 * an axis where the photo is smaller than the frame (a zoom below 1), it is centred.
 */
export function photoPlacement(
  iw: number,
  ih: number,
  fw: number,
  fh: number,
  crop: CropLike,
): Placement {
  if (!(iw > 0 && ih > 0 && fw > 0 && fh > 0)) {
    return { x: 0, y: 0, w: Math.max(fw, 0), h: Math.max(fh, 0) };
  }
  const scale = Math.max(fw / iw, fh / ih) * (crop.zoom ?? 1);
  const w = iw * scale;
  const h = ih * scale;
  return { x: axis(fw, w, crop.cx ?? 0.5), y: axis(fh, h, crop.cy ?? 0.5), w, h };
}

function axis(frame: number, size: number, centre: number): number {
  if (size <= frame) return (frame - size) / 2;
  return Math.min(Math.max(frame / 2 - centre * size, frame - size), 0);
}
