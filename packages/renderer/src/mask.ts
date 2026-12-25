/**
 * Photo frame masks and element blend modes, as `crates/album-render/src/mask.rs` draws them:
 * a frame's outline follows its mask shape (the rounded rectangle for none), and a fade is an
 * alpha ramp drawn over the frame's layer with `DstIn`, with the same stops.
 */

import type {
  Blend,
  Element_Serialize as Element,
  Fade,
  FrameMask_Serialize as FrameMask,
  MaskShape,
} from "@pixalbum/bindings";
import type { BlendMode, Canvas, CanvasKit, Paint, Path } from "canvaskit-wasm";
import { num } from "./geometry";

/** What drawing needs from the caller: CanvasKit and a place to keep objects to delete. */
export interface Keeper {
  readonly ck: CanvasKit;
  keep<T extends { delete(): void }>(item: T): T;
  paint(color?: string, alpha?: number): Paint;
}

/** A smoothstep ramp sampled at t = 0, ¼, ½, ¾, 1: the alphas of a fade from its edge inward. */
export const RAMP = [0, 0.15625, 0.5, 0.84375, 1] as const;

/** A rounded rectangle, the radius limited to half the shorter side. */
export function rounded(
  ck: CanvasKit,
  left: number,
  top: number,
  w: number,
  h: number,
  radius: number,
) {
  const r = Math.max(Math.min(radius, w / 2, h / 2), 0);
  return ck.RRectXY(ck.XYWHRect(left, top, w, h), r, r);
}

const shapeOf = (mask: FrameMask | null | undefined): MaskShape => mask?.shape ?? "rect";

/** The outline of a frame cut to `shape` in a box; only rectangles take the corner radius. */
export function outlinePath(
  k: Keeper,
  shape: MaskShape,
  left: number,
  top: number,
  w: number,
  h: number,
  radius: number,
): Path {
  const { ck } = k;
  const path = k.keep(new ck.PathBuilder());
  switch (shape) {
    case "rect":
      path.addRRect(rounded(ck, left, top, w, h, radius));
      break;
    case "oval":
      path.addOval(ck.XYWHRect(left, top, w, h));
      break;
    case "circle": {
      const d = Math.min(w, h);
      path.addOval(ck.XYWHRect(left + (w - d) / 2, top + (h - d) / 2, d, d));
      break;
    }
    case "arch": {
      // The top is half of an ellipse as wide as the box and `r` tall.
      const r = Math.max(Math.min(w / 2, h), 0);
      path.moveTo(left, top + h);
      path.lineTo(left, top + r);
      path.arcToOval(ck.XYWHRect(left, top, w, 2 * r), 180, 180, false);
      path.lineTo(left + w, top + h);
      path.close();
      break;
    }
  }
  return k.keep(path.detach());
}

/** Clips to the frame's outline; rectangles keep the rounded-rect clip they always had. */
export function clipOutline(
  k: Keeper,
  canvas: Canvas,
  mask: FrameMask | null | undefined,
  w: number,
  h: number,
  radius: number,
): void {
  const shape = shapeOf(mask);
  if (shape === "rect") {
    canvas.clipRRect(rounded(k.ck, 0, 0, w, h, radius), k.ck.ClipOp.Intersect, true);
  } else {
    canvas.clipPath(outlinePath(k, shape, 0, 0, w, h, radius), k.ck.ClipOp.Intersect, true);
  }
}

/** Draws the outline of a box with `paint` (a fill, a stroke, a shadow). */
export function drawOutline(
  k: Keeper,
  canvas: Canvas,
  mask: FrameMask | null | undefined,
  [left, top, w, h]: [number, number, number, number],
  radius: number,
  paint: Paint,
): void {
  const shape = shapeOf(mask);
  if (shape === "rect") canvas.drawRRect(rounded(k.ck, left, top, w, h, radius), paint);
  else canvas.drawPath(outlinePath(k, shape, left, top, w, h, radius), paint);
}

/** Whether the element is a frame with a fade or a brush edge (no border, no shadow). */
export function softEdged(element: Element): boolean {
  return element.kind === "photo" && !!(element.mask?.fade || element.mask?.brush);
}

/** Stops of a ramp `a` long (0–1 of the gradient) at the start and, when `both`, mirrored at the end. */
export function rampStops(a: number, both: boolean): { pos: number[]; alpha: number[] } {
  const len = Math.min(Math.max(a, 0), both ? 0.5 : 1);
  const pos = [0, 1, 2, 3, 4].map((i) => (len * i) / 4);
  const alpha: number[] = [...RAMP];
  if (both) {
    pos.push(...[4, 3, 2, 1, 0].map((i) => 1 - (len * i) / 4));
    alpha.push(...[...RAMP].reverse());
  }
  return { pos, alpha };
}

/** Fades what is in the current layer (`w × h` at the origin) toward the fade's edge. */
export function drawFade(k: Keeper, canvas: Canvas, fade: Fade, w: number, h: number): void {
  const { ck } = k;
  const size = num(fade.size, 1);
  const ramp = (from: [number, number], to: [number, number], a: number, both: boolean) => {
    const { pos, alpha } = rampStops(a, both);
    const shader = k.keep(
      ck.Shader.MakeLinearGradient(
        from,
        to,
        alpha.map((v) => ck.Color4f(0, 0, 0, v)),
        pos,
        ck.TileMode.Clamp,
      ),
    );
    const paint = k.paint();
    paint.setBlendMode(ck.BlendMode.DstIn);
    paint.setShader(shader);
    // The whole layer, as album-render: a rect's anti-aliased edge leaves a faint line.
    canvas.drawPaint(paint);
  };
  switch (fade.edge) {
    case "left":
      ramp([0, 0], [w, 0], size, false);
      break;
    case "right":
      ramp([w, 0], [0, 0], size, false);
      break;
    case "top":
      ramp([0, 0], [0, h], size, false);
      break;
    case "bottom":
      ramp([0, h], [0, 0], size, false);
      break;
    case "edges": {
      const length = (size * Math.min(w, h)) / 2;
      ramp([0, 0], [w, 0], length / w, true);
      ramp([0, 0], [0, h], length / h, true);
      break;
    }
  }
}

/** CanvasKit's mode for a blend. */
export function blendMode(ck: CanvasKit, blend: Blend | null | undefined): BlendMode {
  switch (blend) {
    case "multiply":
      return ck.BlendMode.Multiply;
    case "screen":
      return ck.BlendMode.Screen;
    case "overlay":
      return ck.BlendMode.Overlay;
    case "softLight":
      return ck.BlendMode.SoftLight;
    case "darken":
      return ck.BlendMode.Darken;
    case "lighten":
      return ck.BlendMode.Lighten;
    default:
      return ck.BlendMode.SrcOver;
  }
}
