/**
 * Dry-brush edges on photo frames: `assets/shaders/brush.sksl` drawn with `DstIn` over the
 * frame's layer, as album-render `brush.rs` does with the same uniforms.
 */

import type { Brush, MaskShape } from "@pixalbum/bindings";
import type { Canvas, CanvasKit, RuntimeEffect } from "canvaskit-wasm";
import brush from "../../../assets/shaders/brush.sksl?raw";
import noise from "../../../assets/shaders/noise.sksl?raw";
import { num } from "./geometry";
import { fitRadii, type Keeper, type Radii } from "./mask";

/** How far past the frame the brush pass reaches (see brush.rs). */
const OUTSET_MM = 1;

const SHAPES: Record<MaskShape, number> = {
  rect: 0,
  oval: 1,
  circle: 2,
  arch: 3,
  roundLeft: 4,
  roundRight: 5,
  lens: 6,
  wave: 7,
};

/** The frame's box with the outset: the bounds of a soft-edged frame's layer and brush pass. */
export const softBounds = (w: number, h: number): [number, number, number, number] => {
  const o = OUTSET_MM;
  return [-o, -o, w + o, h + o];
};

/** The full SkSL: the shared noise helpers, then the brush. */
export const brushSource = (): string => `${noise}\n${brush}`;

/** The brush's band in mm: `size` times half the frame's shorter side. */
export const brushWidth = (b: Brush, w: number, h: number): number =>
  Math.max((num(b.size) * Math.min(w, h)) / 2, 0.01);

/** The uniforms, in the shader's order: size (w, h), shape, width, seed, the corner radii. */
export function brushUniforms(
  b: Brush,
  shape: MaskShape,
  w: number,
  h: number,
  radii: Radii,
  seed: number,
): number[] {
  return [w, h, SHAPES[shape], brushWidth(b, w, h), seed, ...fitRadii(radii, w, h)];
}

const effects = new WeakMap<CanvasKit, RuntimeEffect>();

function effect(ck: CanvasKit): RuntimeEffect {
  let made = effects.get(ck);
  if (!made) {
    let error = "";
    made =
      ck.RuntimeEffect.Make(brushSource(), (e) => {
        error = e;
      }) ?? undefined;
    if (!made) throw new Error(`The brush edge did not compile: ${error}`);
    effects.set(ck, made);
  }
  return made;
}

/** Eats the brush edge into what is in the current layer (`w × h` at the origin). */
export function drawBrush(
  k: Keeper,
  canvas: Canvas,
  b: Brush,
  shape: MaskShape,
  w: number,
  h: number,
  radii: Radii,
  seed: number,
): void {
  const { ck } = k;
  const shader = k.keep(effect(ck).makeShader(brushUniforms(b, shape, w, h, radii, seed)));
  const paint = k.paint();
  paint.setBlendMode(ck.BlendMode.DstIn);
  paint.setShader(shader);
  canvas.save();
  canvas.clipRect(ck.LTRBRect(...softBounds(w, h)), ck.ClipOp.Intersect, false);
  canvas.drawPaint(paint);
  canvas.restore();
}
