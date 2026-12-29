/**
 * A photo frame's mask (its shape and a fade into the page), a shape's fade, and every element's
 * blend mode.
 * Both renderers draw them the same way (`packages/renderer/src/mask.ts`, album-render `mask.rs`).
 */

import type {
  Blend,
  Brush,
  Element_Serialize as Element,
  Fade,
  FadeEdge,
  FrameMask_Serialize as FrameMask,
  MaskShape,
} from "@pixalbum/bindings";
import { num } from "@pixalbum/renderer";

export const SHAPES: { id: MaskShape; name: string }[] = [
  { id: "rect", name: "Rectangle" },
  { id: "oval", name: "Oval" },
  { id: "circle", name: "Circle" },
  { id: "arch", name: "Arch" },
  { id: "roundLeft", name: "Round left" },
  { id: "roundRight", name: "Round right" },
  { id: "lens", name: "Lens" },
  { id: "wave", name: "Wave" },
];

export const EDGES: { id: FadeEdge; name: string }[] = [
  { id: "left", name: "Left" },
  { id: "right", name: "Right" },
  { id: "top", name: "Top" },
  { id: "bottom", name: "Bottom" },
  { id: "edges", name: "Edges" },
  { id: "sides", name: "Both sides" },
  { id: "ends", name: "Top, bottom" },
];

export const BLENDS: { id: Blend; name: string }[] = [
  { id: "normal", name: "Normal" },
  { id: "multiply", name: "Multiply" },
  { id: "screen", name: "Screen" },
  { id: "overlay", name: "Overlay" },
  { id: "softLight", name: "Soft light" },
  { id: "darken", name: "Darken" },
  { id: "lighten", name: "Lighten" },
];

/** A fade's size as a share of the frame, as album-doc checks it. */
export const MIN_FADE = 0.05;
/** A new fade's size. */
export const NEW_FADE = 0.4;
/** A new brush edge's size. */
export const NEW_BRUSH = 0.3;

type Photo = Extract<Element, { kind: "photo" }>;

export const isFrame = (e: Element): e is Photo => e.kind === "photo";

export const shapeOf = (e: Element): MaskShape => (isFrame(e) && e.mask?.shape) || "rect";

/** A shape that can fade: any but a line. */
export const fadesAsShape = (e: Element) => e.kind === "shape" && e.shape !== "line";

export const fadeOf = (e: Element): Fade | null =>
  (isFrame(e) && e.mask?.fade) || (e.kind === "shape" && fadesAsShape(e) && e.fade) || null;

export const brushOf = (e: Element): Brush | null => (isFrame(e) && e.mask?.brush) || null;

/** A fade or a brush edge: it casts no shadow, and a frame draws no border. */
export const softEdged = (e: Element): boolean => !!(fadeOf(e) || brushOf(e));

export const blendOf = (e: Element): Blend => e.blend ?? "normal";

/** A change to a mask: `fade: null` or `brush: null` takes it off. */
export interface MaskPatch {
  shape?: MaskShape;
  fade?: Fade | null;
  brush?: Brush | null;
}

/** Applies `patch` to photo frames; a mask that cuts nothing is dropped, as in album-doc. */
export const withMask =
  (patch: MaskPatch) =>
  (e: Element): Element => {
    if (!isFrame(e)) return e;
    const mask: FrameMask = { shape: shapeOf(e) };
    const fade = fadeOf(e);
    if (fade) mask.fade = fade;
    const brush = brushOf(e);
    if (brush) mask.brush = brush;
    if (patch.shape) mask.shape = patch.shape;
    if (patch.fade === null) delete mask.fade;
    else if (patch.fade) mask.fade = { ...patch.fade, size: clampFade(num(patch.fade.size)) };
    if (patch.brush === null) delete mask.brush;
    else if (patch.brush) mask.brush = { size: clampFade(num(patch.brush.size)) };
    const next = { ...e };
    if (mask.shape === "rect") delete mask.shape;
    if (mask.shape || mask.fade || mask.brush) next.mask = mask;
    else delete next.mask;
    return next;
  };

/** Sets the fade of a photo frame or a shape; null takes it off. */
const withFade = (e: Element, fade: Fade | null): Element => {
  if (e.kind !== "shape") return withMask({ fade })(e);
  if (!fadesAsShape(e)) return e;
  const next = { ...e };
  if (fade) next.fade = { ...fade, size: clampFade(num(fade.size)) };
  else delete next.fade;
  return next;
};

/** A fade on `edge`, keeping the size of the fade there is. */
export const withFadeEdge = (edge: FadeEdge | null) => (e: Element) =>
  withFade(e, edge ? { edge, size: num(fadeOf(e)?.size, NEW_FADE) } : null);

/** The fade's size, from 0.05 to 1, on frames and shapes that fade. */
export const withFadeSize = (size: number) => (e: Element) => {
  const fade = fadeOf(e);
  return fade ? withFade(e, { ...fade, size }) : e;
};

/** Turns the brush edge on (keeping its size) or off. */
export const withBrush = (on: boolean) => (e: Element) =>
  withMask({ brush: on ? { size: num(brushOf(e)?.size, NEW_BRUSH) } : null })(e);

/** The brush edge's size, from 0.05 to 1, on frames that have one. */
export const withBrushSize = (size: number) => (e: Element) =>
  brushOf(e) ? withMask({ brush: { size } })(e) : e;

/** Sets the blend mode; Normal is left out of the album, as album-doc writes it. */
export const withBlend =
  (blend: Blend) =>
  (e: Element): Element => {
    const next: Element = { ...e };
    if (blend === "normal") delete next.blend;
    else next.blend = blend;
    return next;
  };

export const clampFade = (size: number) => Math.min(1, Math.max(MIN_FADE, size));
