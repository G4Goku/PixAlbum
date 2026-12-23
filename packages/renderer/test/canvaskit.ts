/** CanvasKit for tests in Node: the CPU raster backend, loaded once. */

import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import CanvasKitInit, { type CanvasKit, type Image } from "canvaskit-wasm";

const require = createRequire(import.meta.url);
const bin = dirname(require.resolve("canvaskit-wasm"));

let loading: Promise<CanvasKit> | null = null;

export function canvasKit(): Promise<CanvasKit> {
  loading ??= CanvasKitInit({ locateFile: (file: string) => join(bin, file) });
  return loading;
}

/** `fixtures/render/` at the repository root. */
export const FIXTURES = resolve(
  dirname(fileURLToPath(import.meta.url)),
  "../../../fixtures/render",
);

export function fixture(name: string): Buffer {
  return readFileSync(join(FIXTURES, name));
}

export function decode(ck: CanvasKit, bytes: Uint8Array): Image {
  const image = ck.MakeImageFromEncoded(bytes);
  if (!image) throw new Error("could not decode the image");
  return image;
}

/** The image's pixels as RGBA, 8 bits each, unpremultiplied. */
export function rgbaPixels(ck: CanvasKit, image: Image): Uint8Array {
  const pixels = image.readPixels(0, 0, {
    width: image.width(),
    height: image.height(),
    colorType: ck.ColorType.RGBA_8888,
    alphaType: ck.AlphaType.Unpremul,
    colorSpace: ck.ColorSpace.SRGB,
  });
  if (!(pixels instanceof Uint8Array)) throw new Error("could not read the pixels");
  return pixels;
}
