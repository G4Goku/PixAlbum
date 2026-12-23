/** The procedural textures: SkSL from `assets/shaders/`, the same files the exporter compiles. */

import type { Texture } from "@pixalbum/bindings";
import type { CanvasKit, RuntimeEffect, Shader } from "canvaskit-wasm";
import canvas from "../../../assets/shaders/canvas.sksl?raw";
import linen from "../../../assets/shaders/linen.sksl?raw";
import noise from "../../../assets/shaders/noise.sksl?raw";
import paper from "../../../assets/shaders/paper.sksl?raw";
import speckle from "../../../assets/shaders/speckle.sksl?raw";
import { rgba } from "./color";

const BODIES: Record<Texture, string> = { paper, linen, canvas, speckle };

/** The full SkSL for a texture: the shared helpers, then the texture itself. */
export function textureSource(texture: Texture): string {
  return `${noise}\n${BODIES[texture]}`;
}

const effects = new WeakMap<CanvasKit, Map<Texture, RuntimeEffect>>();

function effect(ck: CanvasKit, texture: Texture): RuntimeEffect {
  let byTexture = effects.get(ck);
  if (!byTexture) {
    byTexture = new Map();
    effects.set(ck, byTexture);
  }
  let made = byTexture.get(texture);
  if (!made) {
    let error = "";
    made =
      ck.RuntimeEffect.Make(textureSource(texture), (e) => {
        error = e;
      }) ?? undefined;
    if (!made) throw new Error(`The ${texture} texture did not compile: ${error}`);
    byTexture.set(texture, made);
  }
  return made;
}

/**
 * A shader drawing the texture in millimetre coordinates. Uniforms, in order: `color`
 * (4 floats), `ink` (4 floats), `scale`. The caller deletes it.
 */
export function textureShader(
  ck: CanvasKit,
  texture: Texture,
  color: string,
  ink: string,
  scale: number,
): Shader {
  const uniforms = [...rgba(color), ...rgba(ink), scale];
  return effect(ck, texture).makeShader(uniforms);
}
