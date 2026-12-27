/** Print guides for a spread or the cover, in millimetres from the trim box's top-left. */

import type { CoverBox, Preset_Serialize as Preset } from "@pixalbum/bindings";
import { mm } from "../album";
import { coverParts } from "../cover";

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
  /** On a cover sheet: its parts. */
  cover: CoverGuides | null;
}

export interface CoverGuides {
  /** Back, then front. */
  boards: [Area, Area];
  spine: Area;
  /** The hinges between the spine and the boards. */
  joints: [Area, Area];
}

export function spreadGuides(preset: Preset): Guides {
  const parts = coverParts(preset);
  if (parts) return coverGuides(preset, parts);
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
      cover: null,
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
    cover: null,
  };
}

/** A cover sheet: the wrap as bleed, a safe area on each board, the joints and the spine. */
function coverGuides(preset: Preset, parts: CoverBox): Guides {
  const [board, joint, spine, h] = [mm(parts.board), mm(parts.joint), mm(parts.spine), mm(parts.h)];
  const w = 2 * (board + joint) + spine;
  const wrap = mm(preset.bleedMm);
  const safe = mm(preset.safeMm);
  const spineX = board + joint;
  const frontX = spineX + spine + joint;
  const back = { x: 0, y: 0, w: board, h };
  const front = { x: frontX, y: 0, w: board, h };
  const inset = (a: Area) => ({
    x: a.x + safe,
    y: a.y + safe,
    w: a.w - 2 * safe,
    h: a.h - 2 * safe,
  });
  return {
    bleed: { x: -wrap, y: -wrap, w: w + 2 * wrap, h: h + 2 * wrap },
    trim: { x: 0, y: 0, w, h },
    safe: [inset(back), inset(front)],
    fold: null,
    gutter: null,
    cover: {
      boards: [back, front],
      spine: { x: spineX, y: 0, w: spine, h },
      joints: [
        { x: board, y: 0, w: joint, h },
        { x: spineX + spine, y: 0, w: joint, h },
      ],
    },
  };
}
