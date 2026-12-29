/**
 * How an element looks, apart from where it is and what it shows: what Copy style takes and
 * Paste style gives. A frame's border and a shape's outline stand in for each other; a photo's
 * adjustments and mask go to other photo frames only; a shape's foil to shapes; the blend mode
 * goes to any element.
 */

import type {
  Adjust_Serialize as Adjust,
  Blend,
  Element_Serialize as Element,
  Fade,
  Foil,
  FrameMask_Serialize as FrameMask,
  Shadow,
  Stroke,
  TextBox_Serialize as TextBox,
} from "@pixalbum/bindings";

type TextLook = Pick<
  TextBox,
  "font" | "sizePt" | "color" | "align" | "weight" | "italic" | "lineHeight" | "letterSpacing"
>;

export interface Look {
  opacity: number | null;
  shadow: Shadow | null;
  /** Frames and rectangles. */
  radiusMm?: number | null;
  /** Each corner's own radius, or null when they are the same. */
  cornersMm?: Corners | null;
  /** A frame's border or a shape's outline. */
  line?: Stroke | null;
  /** Shapes. */
  fill?: string | null;
  /** Shapes: a metal foil, or null for flat colour. */
  foil?: Foil | null;
  text?: TextLook;
  /** Shapes: a fade toward an edge. */
  fade?: Fade | null;
  /** Photo frames: exposure, contrast, colour. */
  adjust?: Adjust | null;
  /** Photo frames: shape and fade. */
  mask?: FrameMask | null;
  blend: Blend;
}

/** A radius for each corner in mm: top left, top right, bottom right, bottom left. */
export type Corners = [number | null, number | null, number | null, number | null];

/** Frames and rectangles have corners to round. */
export function hasCorners(e: Element): boolean {
  return e.kind === "photo" || (e.kind === "shape" && e.shape === "rectangle");
}

export function lookOf(e: Element): Look {
  const look: Look = {
    opacity: e.opacity,
    shadow: e.shadow ? { ...e.shadow } : null,
    blend: e.blend ?? "normal",
  };
  if (hasCorners(e)) {
    look.radiusMm = (e as Cornered).radiusMm;
    look.cornersMm = (e as Cornered).cornersMm ?? null;
  }
  if (e.kind === "photo") {
    look.line = e.border ? { ...e.border } : null;
    look.adjust = e.adjust ? { ...e.adjust } : null;
    look.mask = e.mask ? { ...e.mask } : null;
  }
  if (e.kind === "shape") {
    look.line = e.stroke ? { ...e.stroke } : null;
    if (e.shape !== "line") look.fill = e.fill;
    look.foil = e.foil ?? null;
    if (e.shape !== "line") look.fade = e.fade ?? null;
  }
  if (e.kind === "text") {
    const { font, sizePt, color, align, weight, italic, lineHeight, letterSpacing } = e;
    look.text = { font, sizePt, color, align, weight, italic, lineHeight, letterSpacing };
  }
  return look;
}

type Cornered = { radiusMm: number | null; cornersMm?: Corners | null };

/** The four corner radii of a frame or rectangle. */
export function cornersOf(e: Element): Corners {
  const { radiusMm, cornersMm } = e as Cornered;
  return cornersMm ?? [radiusMm, radiusMm, radiusMm, radiusMm];
}

/** Gives a frame or rectangle one radius for all corners, or one for each. */
export const withCorners =
  (corners: Corners | null, radiusMm?: number | null) =>
  (e: Element): Element => {
    if (!hasCorners(e)) return e;
    const next = { ...e } as Element & Cornered;
    if (radiusMm !== undefined) next.radiusMm = radiusMm;
    if (corners) next.cornersMm = [...corners];
    else delete next.cornersMm;
    return next;
  };

/** `e` with the parts of `look` that apply to it; a line keeps an outline. */
export function withLook(e: Element, look: Look): Element {
  let next: Element = {
    ...e,
    opacity: look.opacity,
    shadow: look.shadow ? { ...look.shadow } : null,
  };
  if (look.blend === "normal") delete next.blend;
  else next.blend = look.blend;
  if (look.radiusMm !== undefined) {
    next = withCorners(look.cornersMm ?? null, look.radiusMm)(next);
  }
  if (look.line !== undefined) {
    const line = look.line ? { ...look.line } : null;
    if (next.kind === "photo") next.border = line;
    if (next.kind === "shape" && (line || next.shape !== "line")) next.stroke = line;
  }
  // An ornament stays filled.
  if (
    look.fill !== undefined &&
    next.kind === "shape" &&
    next.shape !== "line" &&
    (look.fill !== null || next.shape !== "ornament")
  ) {
    next.fill = look.fill;
  }
  if (look.foil !== undefined && next.kind === "shape") {
    if (look.foil) next.foil = look.foil;
    else delete next.foil;
  }
  if (look.fade !== undefined && next.kind === "shape" && next.shape !== "line") {
    if (look.fade) next.fade = { ...look.fade };
    else delete next.fade;
  }
  if (look.text && next.kind === "text") Object.assign(next, look.text);
  if (look.adjust !== undefined && next.kind === "photo") {
    if (look.adjust) next.adjust = { ...look.adjust };
    else delete next.adjust;
  }
  if (look.mask !== undefined && next.kind === "photo") {
    if (look.mask) next.mask = { ...look.mask };
    else delete next.mask;
  }
  return next as Element;
}
