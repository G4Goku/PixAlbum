/** Ruler ticks along one edge of the canvas, in the preset's unit, measured from the trim. */

import type { Unit } from "@pixalbum/bindings";

export interface Tick {
  /** Millimetres from the trim box's edge. */
  mm: number;
  major: boolean;
  /** Major ticks carry the distance in the unit. */
  label?: string;
}

const UNIT_MM: Record<Unit, number> = { in: 25.4, cm: 10, mm: 1 };
/** Major steps tried, in the unit, smallest first. */
const STEPS: Record<Unit, number[]> = {
  in: [0.25, 0.5, 1, 2, 4, 6, 12, 24],
  cm: [0.5, 1, 2, 5, 10, 20, 50],
  mm: [1, 2, 5, 10, 20, 50, 100, 200, 500],
};
/** Major ticks at least this far apart on screen (CSS px). */
const MIN_MAJOR = 64;
const MIN_MINOR = 7;

/** Ticks between `fromMm` and `toMm` at `zoom` CSS px per mm. */
export function rulerTicks(unit: Unit, zoom: number, fromMm: number, toMm: number): Tick[] {
  const unitMm = UNIT_MM[unit];
  const steps = STEPS[unit];
  const major =
    steps.find((s) => s * unitMm * zoom >= MIN_MAJOR) ?? (steps[steps.length - 1] as number);
  const majorMm = major * unitMm;
  const parts = unit === "in" ? (major < 1 ? 2 : 4) : String(major).startsWith("2") ? 2 : 5;
  const minorMm = majorMm / parts;
  const showMinor = minorMm * zoom >= MIN_MINOR;
  const ticks: Tick[] = [];
  const first = Math.floor(fromMm / majorMm);
  for (let k = first; k * majorMm <= toMm + 1e-9; k++) {
    const m = k * majorMm;
    ticks.push({ mm: m, major: true, label: label(m / unitMm) });
    if (!showMinor) continue;
    for (let j = 1; j < parts; j++) {
      const at = m + j * minorMm;
      if (at <= toMm) ticks.push({ mm: at, major: false });
    }
  }
  return ticks.filter((t) => t.mm >= fromMm - 1e-9);
}

/** "0", "1.5", "12", "0.25", without trailing zeros or "-0". */
function label(v: number): string {
  const r = Math.round(v * 100) / 100;
  return String(Object.is(r, -0) ? 0 : r);
}
