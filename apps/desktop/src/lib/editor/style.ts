/**
 * How an element looks, apart from where it is and what it shows: what Copy style takes and
 * Paste style gives. A frame's border and a shape's outline stand in for each other; a photo's
 * adjustments and mask go to other photo frames only; the blend mode goes to any element.
 */

import type {
  Adjust_Serialize as Adjust,
  Blend,
  Element_Serialize as Element,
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
  /** A frame's border or a shape's outline. */
  line?: Stroke | null;
  /** Shapes. */
  fill?: string | null;
  text?: TextLook;
  /** Photo frames: exposure, contrast, colour. */
  adjust?: Adjust | null;
  /** Photo frames: shape and fade. */
  mask?: FrameMask | null;
  blend: Blend;
}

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
  if (hasCorners(e)) look.radiusMm = (e as { radiusMm: number | null }).radiusMm;
  if (e.kind === "photo") {
    look.line = e.border ? { ...e.border } : null;
    look.adjust = e.adjust ? { ...e.adjust } : null;
    look.mask = e.mask ? { ...e.mask } : null;
  }
  if (e.kind === "shape") {
    look.line = e.stroke ? { ...e.stroke } : null;
    if (e.shape !== "line") look.fill = e.fill;
  }
  if (e.kind === "text") {
    const { font, sizePt, color, align, weight, italic, lineHeight, letterSpacing } = e;
    look.text = { font, sizePt, color, align, weight, italic, lineHeight, letterSpacing };
  }
  return look;
}

/** `e` with the parts of `look` that apply to it; a line keeps an outline. */
export function withLook(e: Element, look: Look): Element {
  const next = { ...e, opacity: look.opacity, shadow: look.shadow ? { ...look.shadow } : null };
  if (look.blend === "normal") delete next.blend;
  else next.blend = look.blend;
  if (look.radiusMm !== undefined && hasCorners(e)) {
    (next as { radiusMm: number | null }).radiusMm = look.radiusMm;
  }
  if (look.line !== undefined) {
    const line = look.line ? { ...look.line } : null;
    if (next.kind === "photo") next.border = line;
    if (next.kind === "shape" && (line || next.shape !== "line")) next.stroke = line;
  }
  if (look.fill !== undefined && next.kind === "shape" && next.shape !== "line") {
    next.fill = look.fill;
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
