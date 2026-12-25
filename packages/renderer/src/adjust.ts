/**
 * Photo adjustments: `assets/shaders/adjust.sksl` over the photo, the shader the exporter runs
 * (`crates/album-render/src/adjust.rs`). The editor's surfaces are sRGB, where the shader's maths
 * is defined.
 */

import type { Adjust_Serialize as Adjust } from "@pixalbum/bindings";
import type { CanvasKit, Image, RuntimeEffect, Shader } from "canvaskit-wasm";
import source from "../../../assets/shaders/adjust.sksl?raw";
import { num } from "./geometry";
import { type LookImage, lutColumns } from "./looks";

/** Contrast, warmth and saturation run from −100 to +100; a look's amount from 0 to 100. */
const MAX_AMOUNT = 100;

/** A look's amount: 100 when not given, as Rust's serde default. */
export function lookAmount(a: Adjust): number {
  return num(a.lookAmount, MAX_AMOUNT);
}

/** The look that shows: none when unset or at 0 %. */
export function activeLook(a: Adjust | null | undefined): string | null {
  return a?.look && lookAmount(a) > 0 ? a.look : null;
}

/** Draws the photo exactly as it is: no adjustments, or all at zero, in colour, with no look. */
export function isNeutral(a: Adjust | null | undefined): boolean {
  return (
    !a ||
    (!a.mono &&
      num(a.exposure) === 0 &&
      num(a.contrast) === 0 &&
      num(a.warmth) === 0 &&
      num(a.saturation) === 0 &&
      !activeLook(a))
  );
}

/** The shader's uniforms, as `Adjust::uniforms` packs them (the look's amount last). */
export function adjustUniforms(a: Adjust): [number, number, number, number, number] {
  const unit = (v: number | null) => num(v) / MAX_AMOUNT;
  return [
    num(a.exposure),
    unit(a.contrast),
    unit(a.warmth),
    a.mono ? -1 : unit(a.saturation),
    activeLook(a) ? lookAmount(a) / MAX_AMOUNT : 0,
  ];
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
 * draw) through `adjust` and its `look` (null: not known or not loaded, drawn without it). The
 * caller deletes all of them; fill the rect with the last.
 */
export function adjustShaders(
  ck: CanvasKit,
  image: Image,
  rect: { x: number; y: number; w: number; h: number },
  adjust: Adjust,
  look: LookImage | null,
): [Shader, Shader, Shader] {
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
  const [exposure, contrast, warmth, saturation, amount] = adjustUniforms(adjust);
  const used = amount > 0 ? look : null;
  const lut = used
    ? used.image.makeShaderOptions(
        ck.TileMode.Clamp,
        ck.TileMode.Clamp,
        ck.FilterMode.Nearest,
        ck.MipmapMode.None,
      )
    : ck.Shader.MakeColor(ck.BLACK, ck.ColorSpace.SRGB);
  const uniforms = [exposure, contrast, warmth, saturation, used ? amount : 0];
  uniforms.push(used ? used.size : 2, used ? lutColumns(used.size) : 1);
  return [photo, lut, effect(ck).makeShaderWithChildren(uniforms, [photo, lut])];
}
