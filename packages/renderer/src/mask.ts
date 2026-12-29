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

/** How far a bulging side comes in at its corners, and a wave's control heights (mask.rs). */
export const BULGE = 0.3;
export const WAVE = [0.6, 0.35] as const;

/** The radius of each corner: top left, top right, bottom right, bottom left. */
export type Radii = readonly [number, number, number, number];

/** An element's corner radii: its own for each corner, or the one for all. */
export function radiiOf(e: {
  radiusMm?: number | null;
  cornersMm?: readonly (number | null)[] | null;
}): Radii {
  const all = num(e.radiusMm);
  const [tl, tr, br, bl] = e.cornersMm ?? [all, all, all, all];
  return [num(tl), num(tr), num(br), num(bl)];
}

/** `radii` made to fit `w × h`, as mask.rs `fit_radii`. */
export function fitRadii(radii: Radii, w: number, h: number): Radii {
  const [tl, tr, br, bl] = radii.map((r) => Math.max(r, 0)) as unknown as Radii;
  if (tl === tr && tr === br && br === bl) {
    const r = Math.max(Math.min(tl, w / 2, h / 2), 0);
    return [r, r, r, r];
  }
  const side = (length: number, a: number, b: number) => (a + b > length ? length / (a + b) : 1);
  const k = Math.max(
    Math.min(side(w, tl, tr), side(w, bl, br), side(h, tl, bl), side(h, tr, br)),
    0,
  );
  return [tl * k, tr * k, br * k, bl * k];
}

/** A rounded rectangle. */
export function rounded(
  ck: CanvasKit,
  left: number,
  top: number,
  w: number,
  h: number,
  radii: Radii,
) {
  const rect = ck.XYWHRect(left, top, w, h);
  const [tl, tr, br, bl] = fitRadii(radii, w, h);
  if (tl === tr && tr === br && br === bl) return ck.RRectXY(rect, tl, tl);
  return Float32Array.of(...rect, tl, tl, tr, tr, br, br, bl, bl);
}

const shapeOf = (mask: FrameMask | null | undefined): MaskShape => mask?.shape ?? "rect";

/** The outline of a frame cut to `shape` in a box; only rectangles take the corner radii. */
export function outlinePath(
  k: Keeper,
  shape: MaskShape,
  left: number,
  top: number,
  w: number,
  h: number,
  radii: Radii,
): Path {
  const { ck } = k;
  const path = k.keep(new ck.PathBuilder());
  switch (shape) {
    case "rect":
      path.addRRect(rounded(ck, left, top, w, h, radii));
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
    case "roundLeft":
    case "roundRight":
    case "lens": {
      // Each bulging side is a parabola that touches the box halfway down.
      const l = shape === "roundRight" ? 0 : BULGE * w;
      const r = shape === "roundLeft" ? 0 : BULGE * w;
      const [right, bottom, middle] = [left + w, top + h, top + h / 2];
      path.moveTo(left + l, top);
      path.lineTo(right - r, top);
      path.quadTo(right + r, middle, right - r, bottom);
      path.lineTo(left + l, bottom);
      path.quadTo(left - l, middle, left + l, top);
      path.close();
      break;
    }
    case "wave": {
      const [a, b] = WAVE;
      path.moveTo(left, top);
      path.cubicTo(left + w / 3, top + a * h, left + (2 * w) / 3, top + b * h, left + w, top + h);
      path.lineTo(left, top + h);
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
  radii: Radii,
): void {
  const shape = shapeOf(mask);
  if (shape === "rect") {
    canvas.clipRRect(rounded(k.ck, 0, 0, w, h, radii), k.ck.ClipOp.Intersect, true);
  } else {
    canvas.clipPath(outlinePath(k, shape, 0, 0, w, h, radii), k.ck.ClipOp.Intersect, true);
  }
}

/** Draws the outline of a box with `paint` (a fill, a stroke, a shadow). */
export function drawOutline(
  k: Keeper,
  canvas: Canvas,
  mask: FrameMask | null | undefined,
  [left, top, w, h]: [number, number, number, number],
  radii: Radii,
  paint: Paint,
): void {
  const shape = shapeOf(mask);
  if (shape === "rect") canvas.drawRRect(rounded(k.ck, left, top, w, h, radii), paint);
  else canvas.drawPath(outlinePath(k, shape, left, top, w, h, radii), paint);
}

/**
 * Whether the element is a frame with a fade or a brush edge (no border, no shadow), or a shape
 * that fades (no shadow).
 */
export function softEdged(element: Element): boolean {
  if (element.kind === "photo") return !!(element.mask?.fade || element.mask?.brush);
  return element.kind === "shape" && shapeFade(element) !== null;
}

/** The fade a shape draws with: lines have none. */
export function shapeFade(shape: Extract<Element, { kind: "shape" }>): Fade | null {
  const drawn = shape.shape !== "line" && num(shape.rect.w) > 0 && num(shape.rect.h) > 0;
  return (drawn && shape.fade) || null;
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
    case "sides":
      ramp([0, 0], [w, 0], size / 2, true);
      break;
    case "ends":
      ramp([0, 0], [0, h], size / 2, true);
      break;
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
