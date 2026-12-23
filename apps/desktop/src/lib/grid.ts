/** Thumbnail size limits for the grid's size slider, in CSS pixels. */
export const THUMB_MIN = 96;
export const THUMB_MAX = 320;
export const THUMB_DEFAULT = 168;
export const GRID_GAP = 6;

export interface GridLayout {
  columns: number;
  /** The cell edge after spreading the columns across the full width. */
  cell: number;
  rows: number;
}

/**
 * Columns of about `target` px across `width`, stretched to fill it, so the grid has no ragged
 * right edge.
 */
export function gridLayout(width: number, target: number, count: number, gap = GRID_GAP) {
  const columns = Math.max(1, Math.floor((width + gap) / (target + gap)));
  const cell = Math.max(1, Math.floor((width - gap * (columns - 1)) / columns));
  return { columns, cell, rows: Math.ceil(count / columns) } satisfies GridLayout;
}

/** The ids in rows `first`..`last` (inclusive) of a grid with `columns` columns. */
export function idsInRows(ids: readonly number[], columns: number, first: number, last: number) {
  return ids.slice(first * columns, (last + 1) * columns);
}

/**
 * The box a photo of `aspect` (width ÷ height × 1000) fills inside `width` × `height` px (a
 * square when `height` is left out), for a placeholder of the right shape before the thumbnail
 * arrives.
 */
export function fitBox(
  aspect: number,
  width: number,
  height = width,
): { width: number; height: number } {
  const ratio = aspect / 1000;
  return ratio >= width / height
    ? { width, height: Math.round(width / ratio) }
    : { width: Math.round(height * ratio), height };
}
