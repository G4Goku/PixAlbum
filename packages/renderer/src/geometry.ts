/** Spread sizes and gradient lines; mirrors the Rust renderer. */

import type { Preset_Serialize as Preset } from "@pixalbum/bindings";

/** A number from the bindings (Rust f64 arrives as `number | null`). */
export function num(v: number | null | undefined, fallback = 0): number {
  return typeof v === "number" && Number.isFinite(v) ? v : fallback;
}

/** The trim box and bleed of a spread, in millimetres. */
export function spreadBox(preset: Preset): { w: number; h: number; bleed: number } {
  return {
    w: num(preset.page.w) * preset.pagesPerSpread,
    h: num(preset.page.h),
    bleed: num(preset.bleedMm),
  };
}

/** The size in pixels of a spread with bleed at `pxPerMm`. */
export function spreadPixels(preset: Preset, pxPerMm: number): { w: number; h: number } {
  const s = spreadBox(preset);
  // Rust rounds an f32 product; Math.fround keeps the same rounding.
  const px = (mm: number) => Math.round(Math.fround(Math.fround(mm) * Math.fround(pxPerMm)));
  return { w: px(s.w + 2 * s.bleed), h: px(s.h + 2 * s.bleed) };
}

/**
 * The gradient line for a CSS-style angle (degrees; 90 runs left to right, 180 top to bottom):
 * through the centre, long enough that the corners get the end colours.
 */
export function gradientPoints(
  area: { l: number; t: number; r: number; b: number },
  angle: number,
): [number, number, number, number] {
  const rad = (angle * Math.PI) / 180;
  const dx = Math.sin(rad);
  const dy = -Math.cos(rad);
  const w = area.r - area.l;
  const h = area.b - area.t;
  const half = (w * Math.abs(dx) + h * Math.abs(dy)) / 2;
  const cx = area.l + w / 2;
  const cy = area.t + h / 2;
  return [cx - dx * half, cy - dy * half, cx + dx * half, cy + dy * half];
}
