/**
 * Photo adjustments: `assets/shaders/adjust.sksl` over the photo, the shader the exporter runs
 * (`crates/album-render/src/adjust.rs`). The editor's surfaces are sRGB, where the shader's maths
 * is defined.
 */

import type { Adjust_Serialize as Adjust } from "@pixalbum/bindings";
import type { CanvasKit, Image, RuntimeEffect, Shader } from "canvaskit-wasm";
import source from "../../../assets/shaders/adjust.sksl?raw";
import { num } from "./geometry";

/** Contrast, warmth and saturation run from −100 to +100. */
const MAX_AMOUNT = 100;

/** Draws the photo exactly as it is: no adjustments, or all at zero and in colour. */
export function isNeutral(a: Adjust | null | undefined): boolean {
  return (
    !a ||
    (!a.mono &&
      num(a.exposure) === 0 &&
      num(a.contrast) === 0 &&
      num(a.warmth) === 0 &&
      num(a.saturation) === 0)
  );
}

/** The shader's uniforms, as `Adjust::uniforms` packs them. */
export function adjustUniforms(a: Adjust): number[] {
  const unit = (v: number | null) => num(v) / MAX_AMOUNT;
  return [num(a.exposure), unit(a.contrast), unit(a.warmth), a.mono ? -1 : unit(a.saturation)];
}

const effects = new WeakMap<CanvasKit, RuntimeEffect>();

function effect(ck: CanvasKit): RuntimeEffect {
  let made = effects.get(ck);
  if (!made) {
    let error = "";
    made =
      ck.RuntimeEffect.Make(source, (e) => {
        error = e;
      }) ?? undefined;
    if (!made) throw new Error(`The photo adjustments did not compile: ${error}`);
    effects.set(ck, made);
  }
  return made;
}

/**
 * Shaders drawing `image` stretched over the rect `x, y, w, h` (linear sampling, as plain photos
 * draw) through `adjust`. The caller deletes both; fill the rect with the second.
 */
export function adjustShaders(
  ck: CanvasKit,
  image: Image,
  rect: { x: number; y: number; w: number; h: number },
  adjust: Adjust,
): [Shader, Shader] {
  const place = ck.Matrix.multiply(
    ck.Matrix.translated(rect.x, rect.y),
    ck.Matrix.scaled(rect.w / image.width(), rect.h / image.height()),
  );
  const photo = image.makeShaderOptions(
    ck.TileMode.Clamp,
    ck.TileMode.Clamp,
    ck.FilterMode.Linear,
    ck.MipmapMode.None,
    place,
  );
  return [photo, effect(ck).makeShaderWithChildren(adjustUniforms(adjust), [photo])];
}
