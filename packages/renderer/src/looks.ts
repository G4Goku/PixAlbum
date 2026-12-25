/**
 * Looks: 3D LUTs (`.cube` files) for the adjustment shader, read as `crates/album-doc/src/look.rs`
 * reads them and laid out as `crates/album-render/src/adjust.rs` lays them out.
 */

import type { CanvasKit, Image } from "canvaskit-wasm";

/** Smallest and largest `LUT_3D_SIZE` read. */
export const LUT_MIN = 2;
export const LUT_MAX = 64;

/** A 3D LUT on sRGB-encoded colour: `size³` RGB triples, red fastest, then green, then blue. */
export interface Lut {
  size: number;
  rgb: Float32Array;
}

/** A LUT ready for the shader: its image from `lutImage` and its size. */
export interface LookImage {
  image: Image;
  size: number;
}

/** Reads a `.cube` file, or throws an Error saying what is wrong with it. */
export function parseCube(text: string): Lut {
  let size = 0;
  const rgb: number[] = [];
  const lines = text.split(/\r?\n/);
  for (const [n, raw] of lines.entries()) {
    const line = raw.trim();
    if (line === "" || line.startsWith("#")) continue;
    const words = line.split(/\s+/);
    const first = words[0];
    if (first === "TITLE") continue;
    if (first === "LUT_1D_SIZE") throw new Error("1D LUTs are not looks: use a 3D .cube file.");
    if (first === "LUT_3D_SIZE") {
      const s = Number(words[1]);
      if (!Number.isInteger(s) || s < LUT_MIN || s > LUT_MAX) {
        throw new Error(`LUT_3D_SIZE must be from ${LUT_MIN} to ${LUT_MAX}.`);
      }
      size = s;
      continue;
    }
    if (first === "DOMAIN_MIN" || first === "DOMAIN_MAX") {
      const want = first === "DOMAIN_MIN" ? 0 : 1;
      const values = words.slice(1).map(Number);
      if (values.length !== 3 || values.some((v) => v !== want)) {
        throw new Error("Only LUTs over 0 to 1 can be read.");
      }
      continue;
    }
    const values = words.map(Number);
    if (values.length !== 3 || values.some((v) => !Number.isFinite(v))) {
      throw new Error(`Line ${n + 1} is not a colour.`);
    }
    rgb.push(...values);
  }
  if (!size) throw new Error("The file has no LUT_3D_SIZE.");
  const want = size ** 3;
  if (rgb.length !== want * 3) {
    throw new Error(`A ${size}³ LUT has ${want} colours; the file has ${rgb.length / 3}.`);
  }
  return { size, rgb: Float32Array.from(rgb) };
}

/** Tiles a row for a LUT of `size`: about square. */
export function lutColumns(size: number): number {
  let c = 1;
  while (c * c < size) c++;
  return c;
}

/**
 * The LUT as the shader reads it: blue slices as tiles, `lutColumns` to a row, red across and
 * green down inside a tile. Half-float RGBA (WebGL samples it; 32-bit floats Skia's GPU backend
 * does not), tagged sRGB like the shader's working space. Skia rounds to half floats, as in
 * export. The caller deletes it.
 */
export function lutImage(ck: CanvasKit, lut: Lut): Image | null {
  const n = lut.size;
  const cols = lutColumns(n);
  const rows = Math.ceil(n / cols);
  const w = cols * n;
  const h = rows * n;
  const px = new Float32Array(w * h * 4);
  for (let b = 0; b < n; b++) {
    const tx = (b % cols) * n;
    const ty = Math.floor(b / cols) * n;
    for (let g = 0; g < n; g++) {
      for (let r = 0; r < n; r++) {
        const at = ((ty + g) * w + tx + r) * 4;
        const from = (r + n * (g + n * b)) * 3;
        px.set(lut.rgb.subarray(from, from + 3), at);
        px[at + 3] = 1;
      }
    }
  }
  const info = {
    width: w,
    height: h,
    colorType: ck.ColorType.RGBA_F32,
    alphaType: ck.AlphaType.Premul,
    colorSpace: ck.ColorSpace.SRGB,
  };
  // MakeImage copies bytes: hand it the floats' bytes, not the floats.
  const floats = ck.MakeImage(info, new Uint8Array(px.buffer), w * 16);
  if (!floats) return null;
  const halfInfo = { ...info, colorType: ck.ColorType.RGBA_F16 };
  const half = floats.readPixels(0, 0, halfInfo);
  floats.delete();
  if (!half) return null;
  const bytes = new Uint8Array(half.buffer, half.byteOffset, half.byteLength);
  return ck.MakeImage(halfInfo, bytes, w * 8);
}
