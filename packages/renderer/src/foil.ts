/**
 * Metal foils: `assets/shaders/foil.sksl` as the fill (a line's stroke) of a shape, in the
 * shape's own millimetres, as album-render `foil.rs` paints it with the same uniforms.
 */

import type { Foil } from "@pixalbum/bindings";
import type { CanvasKit, RuntimeEffect, Shader } from "canvaskit-wasm";
import foil from "../../../assets/shaders/foil.sksl?raw";
import noise from "../../../assets/shaders/noise.sksl?raw";
import { rgba } from "./color";
import type { Keeper } from "./mask";
import { ORNAMENTS } from "./ornaments";

/** The full SkSL: the shared noise helpers, then the foil. */
export const foilSource = (): string => `${noise}\n${foil}`;

/** The uniforms, in the shader's order: dark, mid, light (4 floats each), size (w, h), seed. */
export function foilUniforms(f: Foil, w: number, h: number, seed: number): number[] {
  const [dark, mid, light] = ORNAMENTS.foils[f];
  return [...rgba(dark), ...rgba(mid), ...rgba(light), w, h, seed % 997];
}

const effects = new WeakMap<CanvasKit, RuntimeEffect>();

function effect(ck: CanvasKit): RuntimeEffect {
  let made = effects.get(ck);
  if (!made) {
    let error = "";
    made =
      ck.RuntimeEffect.Make(foilSource(), (e) => {
        error = e;
      }) ?? undefined;
    if (!made) throw new Error(`The foil did not compile: ${error}`);
    effects.set(ck, made);
  }
  return made;
}

/** The foil's shader for a `w × h` shape. */
export function foilShader(k: Keeper, f: Foil, w: number, h: number, seed: number): Shader {
  return k.keep(effect(k.ck).makeShader(foilUniforms(f, w, h, seed)));
}
