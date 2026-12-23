/**
 * Editor ↔ export parity: CanvasKit (CPU raster, in Node) draws every spread of the parity album
 * and must match the goldens that skia-safe rendered (`crates/album-render/tests/goldens.rs`).
 * On a mismatch the CanvasKit image is written to the system temp folder for a look.
 */

import { mkdirSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { Album_Serialize as Album } from "@pixalbum/bindings";
import type { Image } from "canvaskit-wasm";
import { describe, expect, it } from "vitest";
import { drawSpread } from "../src/draw";
import { spreadPixels } from "../src/geometry";
import { canvasKit, decode, fixture, rgbaPixels } from "./canvaskit";
import { ssim } from "./ssim";

/** CanvasKit (wasm) against native Skia: the same engine, so only rounding differs. */
const MIN_SSIM = 0.995;

interface Manifest {
  pxPerMm: number;
  photos: Record<string, string>;
  goldens: string[];
}

describe("parity with the export renderer", () => {
  it("draws every parity spread like skia-safe", async () => {
    const ck = await canvasKit();
    const manifest = JSON.parse(fixture("manifest.json").toString("utf8")) as Manifest;
    const album = JSON.parse(fixture("album.json").toString("utf8")) as Album;
    const photos = new Map<number, Image>();
    for (const [id, file] of Object.entries(manifest.photos)) {
      photos.set(Number(id), decode(ck, fixture(file)));
    }
    expect(manifest.goldens.length).toBe(album.spreads.length);
    const scores: string[] = [];
    const failures: string[] = [];
    manifest.goldens.forEach((name, index) => {
      const { w, h } = spreadPixels(album.preset, manifest.pxPerMm);
      const surface = ck.MakeSurface(w, h);
      if (!surface) throw new Error("no CPU surface");
      const canvas = surface.getCanvas();
      canvas.clear(ck.WHITE);
      drawSpread(ck, canvas, album, index, manifest.pxPerMm, (id) => photos.get(id) ?? null);
      surface.flush();
      const drawn = surface.makeImageSnapshot();
      const golden = decode(ck, fixture(name));
      expect([golden.width(), golden.height()]).toEqual([w, h]);
      const score = ssim(rgbaPixels(ck, drawn), rgbaPixels(ck, golden), w, h);
      scores.push(`${name} ${score.toFixed(5)}`);
      if (score < MIN_SSIM) {
        const dir = join(tmpdir(), "pixalbum-parity");
        mkdirSync(dir, { recursive: true });
        const out = join(dir, name);
        writeFileSync(out, drawn.encodeToBytes() ?? new Uint8Array());
        failures.push(`${name}: SSIM ${score.toFixed(5)} < ${MIN_SSIM} (CanvasKit image: ${out})`);
      }
      drawn.delete();
      golden.delete();
      surface.delete();
    });
    console.info(`parity SSIM\n  ${scores.join("\n  ")}`);
    expect(failures).toEqual([]);
  });
});
