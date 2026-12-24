/** Print guides for a spread, in millimetres from the trim box's top-left. */

import type { Preset_Serialize as Preset } from "@pixalbum/bindings";
import { mm } from "../album";

export interface Area {
  x: number;
  y: number;
  w: number;
  h: number;
}

export interface Guides {
  /** What gets printed before trimming. */
  bleed: Area;
  trim: Area;
  /** Where text and faces are safe: one area per page. */
  safe: Area[];
  /** The fold between facing pages, and the band around it to keep clear. */
  fold: number | null;
  gutter: Area | null;
}

export function spreadGuides(preset: Preset): Guides {
  const pw = mm(preset.page.w);
  const h = mm(preset.page.h);
  const pages = preset.pagesPerSpread;
  const w = pw * pages;
  const bleed = mm(preset.bleedMm);
  const safe = mm(preset.safeMm);
  const gutter = mm(preset.gutterMm);
  const trim = { x: 0, y: 0, w, h };
  const bleedArea = { x: -bleed, y: -bleed, w: w + 2 * bleed, h: h + 2 * bleed };
  if (pages < 2) {
    return {
      bleed: bleedArea,
      trim,
      safe: [{ x: safe, y: safe, w: pw - 2 * safe, h: h - 2 * safe }],
      fold: null,
      gutter: null,
    };
  }
  const inner = Math.max(gutter, 0);
  return {
    bleed: bleedArea,
    trim,
    safe: [
      { x: safe, y: safe, w: pw - safe - inner, h: h - 2 * safe },
      { x: pw + inner, y: safe, w: pw - safe - inner, h: h - 2 * safe },
    ],
    fold: pw,
    gutter: inner > 0 ? { x: pw - inner, y: 0, w: 2 * inner, h } : null,
  };
}
