/**
 * The editor's view of a spread: `zoom` is screen (CSS) pixels per millimetre and `x`, `y` are
 * where the trim box's top-left corner sits in the canvas, in CSS pixels.
 */

export interface View {
  zoom: number;
  x: number;
  y: number;
}

export interface Box {
  w: number;
  h: number;
  bleed: number;
}

/** CSS pixels per millimetre at 100 % (actual size on a 96 dpi screen). */
export const ACTUAL_SIZE = 96 / 25.4;
/** Largest zoom: 800 %. */
export const MAX_ZOOM = ACTUAL_SIZE * 8;
/** Space left around the spread when it fits the canvas, in CSS pixels. */
export const FIT_PADDING = 32;
/** The zooms that steps stop at, in percent, as in Photoshop. */
const STOPS = [
  5,
  6.25,
  25 / 3,
  12.5,
  50 / 3,
  25,
  100 / 3,
  50,
  200 / 3,
  100,
  200,
  300,
  400,
  500,
  600,
  700,
  800,
];

/** The view that shows the whole spread, bleed included, centred in a `w × h` canvas. */
export function fitView(canvas: { w: number; h: number }, box: Box): View {
  const fullW = box.w + 2 * box.bleed;
  const fullH = box.h + 2 * box.bleed;
  const zoom = Math.max(
    Math.min((canvas.w - 2 * FIT_PADDING) / fullW, (canvas.h - 2 * FIT_PADDING) / fullH),
    0.05,
  );
  return { zoom, x: (canvas.w - box.w * zoom) / 2, y: (canvas.h - box.h * zoom) / 2 };
}

/** Smallest zoom: half of what fits, so the spread can be seen small in the middle. */
export function minZoom(fit: View): number {
  return Math.min(fit.zoom / 2, ACTUAL_SIZE / 10);
}

/** Zooms to `zoom` (clamped) keeping the point under the screen position `(px, py)` still. */
export function zoomAt(view: View, zoom: number, px: number, py: number, min: number): View {
  const z = Math.min(Math.max(zoom, min), MAX_ZOOM);
  const mx = (px - view.x) / view.zoom;
  const my = (py - view.y) / view.zoom;
  return { zoom: z, x: px - mx * z, y: py - my * z };
}

/** The next round zoom up (1) or down (-1): Ctrl+=, Ctrl+- and the zoom tool's click. */
export function zoomStop(zoom: number, dir: 1 | -1): number {
  const percent = (zoom / ACTUAL_SIZE) * 100;
  // A zoom that shows as the same number counts as that stop already.
  const next =
    dir === 1
      ? STOPS.find((s) => s > percent * 1.01)
      : [...STOPS].reverse().find((s) => s < percent * 0.99);
  return ((next ?? (dir === 1 ? 800 : 5)) / 100) * ACTUAL_SIZE;
}

/** The view moved by `dx`, `dy` CSS pixels. */
export function panBy(view: View, dx: number, dy: number): View {
  return { ...view, x: view.x + dx, y: view.y + dy };
}

/** Screen position (CSS px) of a point in millimetres. */
export function toScreen(view: View, mmX: number, mmY: number): [number, number] {
  return [view.x + mmX * view.zoom, view.y + mmY * view.zoom];
}

/** The point in millimetres under a screen position (CSS px). */
export function toMm(view: View, px: number, py: number): [number, number] {
  return [(px - view.x) / view.zoom, (py - view.y) / view.zoom];
}

/** The zoom as a percentage of actual size, rounded. */
export function zoomPercent(zoom: number): number {
  return Math.round((zoom / ACTUAL_SIZE) * 100);
}
