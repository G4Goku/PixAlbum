/**
 * Editor ↔ export parity: CanvasKit (CPU raster, in Node) draws every spread of the parity album
 * and must match the goldens that skia-safe rendered (`crates/album-render/tests/goldens.rs`).
 * On a mismatch the CanvasKit image is written to the system temp folder for a look.
 */

import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import type { Album_Serialize as Album } from "@pixalbum/bindings";
import type { CanvasKit, Image } from "canvaskit-wasm";
import { describe, expect, it } from "vitest";
import { drawSpread } from "../src/draw";
import { allFiles, FontSet } from "../src/fonts";
import { spreadPixels } from "../src/geometry";
import { type LookImage, lutImage, parseCube } from "../src/looks";
import { textMetrics } from "../src/text";
import { canvasKit, decode, FIXTURES, fixture, rgbaPixels } from "./canvaskit";
import { ssim } from "./ssim";

/** CanvasKit (wasm) against native Skia: the same engine, so only rounding differs. */
const MIN_SSIM = 0.995;
/**
 * Text: the same layout (checked to 0.01 mm below), but glyph edges are shaded by FreeType in
 * CanvasKit and by DirectWrite in native Skia on Windows. Measured lowest 0.9870, at this small
 * test size where edges are a large share of the picture.
 */
const MIN_TEXT_SSIM = 0.98;

interface Manifest {
  pxPerMm: number;
  photos: Record<string, string>;
  goldens: string[];
}

interface TextCase {
  spread: number;
  id: number;
  heightMm: number;
  widthMm: number;
  lines: number;
}

function loadFonts(ck: CanvasKit): FontSet {
  const fonts = new FontSet(ck);
  for (const file of allFiles()) {
    const bytes = readFileSync(join(resolve(FIXTURES, "../../assets/fonts"), file));
    fonts.add(file, bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
  }
  return fonts;
}

/** The built-in looks from `assets/looks`, as the editor loads them. */
function loadLooks(ck: CanvasKit): Map<string, LookImage> {
  const dir = resolve(FIXTURES, "../../assets/looks");
  const index = JSON.parse(readFileSync(join(dir, "looks.json"), "utf8")) as { id: string }[];
  const looks = new Map<string, LookImage>();
  for (const { id } of index) {
    const lut = parseCube(readFileSync(join(dir, `${id}.cube`), "utf8"));
    const image = lutImage(ck, lut);
    if (!image) throw new Error(`no LUT image for ${id}`);
    looks.set(id, { image, size: lut.size });
  }
  return looks;
}

function album(): Album {
  return JSON.parse(fixture("album.json").toString("utf8")) as Album;
}

describe("parity with the export renderer", () => {
  it("lays text out like skia-safe", async () => {
    const ck = await canvasKit();
    const fonts = loadFonts(ck);
    const spreads = album().spreads;
    const cases = JSON.parse(fixture("text-cases.json").toString("utf8")) as TextCase[];
    expect(cases.length).toBeGreaterThan(20);
    for (const c of cases) {
      const t = spreads[c.spread]?.elements.find((e) => e.id === c.id);
      if (t?.kind !== "text") throw new Error(`no text ${c.id}`);
      const m = textMetrics(ck, fonts, t);
      expect(m?.lines, `text ${c.id} lines`).toBe(c.lines);
      expect(Math.abs((m?.heightMm ?? 0) - c.heightMm), `text ${c.id} height`).toBeLessThan(0.01);
      expect(Math.abs((m?.widthMm ?? 0) - c.widthMm), `text ${c.id} width`).toBeLessThan(0.01);
    }
    fonts.delete();
  });

  it("draws every parity spread like skia-safe", async () => {
    const ck = await canvasKit();
    const manifest = JSON.parse(fixture("manifest.json").toString("utf8")) as Manifest;
    const doc = album();
    const photos = new Map<number, Image>();
    for (const [id, file] of Object.entries(manifest.photos)) {
      photos.set(Number(id), decode(ck, fixture(file)));
    }
    const fonts = loadFonts(ck);
    const looks = loadLooks(ck);
    expect(manifest.goldens.length).toBe(doc.spreads.length);
    const scores: string[] = [];
    const failures: string[] = [];
    manifest.goldens.forEach((name, index) => {
      const { w, h } = spreadPixels(doc.preset, manifest.pxPerMm);
      const surface = ck.MakeSurface(w, h);
      if (!surface) throw new Error("no CPU surface");
      const canvas = surface.getCanvas();
      canvas.clear(ck.WHITE);
      drawSpread(ck, canvas, doc, index, manifest.pxPerMm, (id) => photos.get(id) ?? null, {
        fonts,
        looks: (id) => looks.get(id) ?? null,
      });
      surface.flush();
      const drawn = surface.makeImageSnapshot();
      const golden = decode(ck, fixture(name));
      expect([golden.width(), golden.height()]).toEqual([w, h]);
      const score = ssim(rgbaPixels(ck, drawn), rgbaPixels(ck, golden), w, h);
      const min = name.includes("-text-") ? MIN_TEXT_SSIM : MIN_SSIM;
      scores.push(`${name} ${score.toFixed(5)}`);
      if (score < min) {
        const dir = join(tmpdir(), "pixalbum-parity");
        mkdirSync(dir, { recursive: true });
        const out = join(dir, name);
        writeFileSync(out, drawn.encodeToBytes() ?? new Uint8Array());
        failures.push(`${name}: SSIM ${score.toFixed(5)} < ${min} (CanvasKit image: ${out})`);
      }
      drawn.delete();
      golden.delete();
      surface.delete();
    });
    fonts.delete();
    for (const look of looks.values()) look.image.delete();
    console.info(`parity SSIM\n  ${scores.join("\n  ")}`);
    expect(failures).toEqual([]);
  });
});
