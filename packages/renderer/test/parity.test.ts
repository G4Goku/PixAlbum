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
import { allFiles, FontSet, type StyleKey, setOwnFonts } from "../src/fonts";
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
  /** An own family for the tests, each file a bundled one under another name. */
  ownFonts: { family: string; files: Partial<Record<StyleKey, string>> };
  /** The cover view (an album of one spread on the cover sheet) and its golden. */
  cover: { album: string; golden: string };
}

interface Drawing {
  ck: CanvasKit;
  pxPerMm: number;
  photos: Map<number, Image>;
  fonts: FontSet;
  looks: Map<string, LookImage>;
}

/** Draws spread `index` of `doc` and scores it against golden `name`; a failure line, if any. */
function compare(d: Drawing, doc: Album, index: number, name: string, min: number) {
  const { ck } = d;
  const { w, h } = spreadPixels(doc.preset, d.pxPerMm);
  const surface = ck.MakeSurface(w, h);
  if (!surface) throw new Error("no CPU surface");
  const canvas = surface.getCanvas();
  canvas.clear(ck.WHITE);
  drawSpread(ck, canvas, doc, index, d.pxPerMm, (id) => d.photos.get(id) ?? null, {
    fonts: d.fonts,
    looks: (id) => d.looks.get(id) ?? null,
  });
  surface.flush();
  const drawn = surface.makeImageSnapshot();
  const golden = decode(ck, fixture(name));
  expect([golden.width(), golden.height()]).toEqual([w, h]);
  const score = ssim(rgbaPixels(ck, drawn), rgbaPixels(ck, golden), w, h);
  let failure: string | null = null;
  if (score < min) {
    const dir = join(tmpdir(), "pixalbum-parity");
    mkdirSync(dir, { recursive: true });
    const out = join(dir, name);
    writeFileSync(out, drawn.encodeToBytes() ?? new Uint8Array());
    failure = `${name}: SSIM ${score.toFixed(5)} < ${min} (CanvasKit image: ${out})`;
  }
  drawn.delete();
  golden.delete();
  surface.delete();
  return { score, failure };
}

async function drawing(manifest: Manifest): Promise<Drawing> {
  const ck = await canvasKit();
  const photos = new Map<number, Image>();
  for (const [id, file] of Object.entries(manifest.photos)) {
    photos.set(Number(id), decode(ck, fixture(file)));
  }
  return { ck, pxPerMm: manifest.pxPerMm, photos, fonts: loadFonts(ck), looks: loadLooks(ck) };
}

function release(d: Drawing) {
  d.fonts.delete();
  for (const look of d.looks.values()) look.image.delete();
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
  const add = (id: string, file: string) => {
    const bytes = readFileSync(join(resolve(FIXTURES, "../../assets/fonts"), file));
    fonts.add(id, bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength));
  };
  for (const file of allFiles()) add(file, file);
  const { ownFonts } = JSON.parse(fixture("manifest.json").toString("utf8")) as Manifest;
  const id = (key: string) => `nila-${key}.ttf`;
  const made = Object.entries(ownFonts.files);
  setOwnFonts([
    { family: ownFonts.family, files: Object.fromEntries(made.map(([key]) => [key, id(key)])) },
  ]);
  for (const [key, file] of made) add(id(key), file);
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
    const manifest = JSON.parse(fixture("manifest.json").toString("utf8")) as Manifest;
    const doc = album();
    const d = await drawing(manifest);
    expect(manifest.goldens.length).toBe(doc.spreads.length);
    const scores: string[] = [];
    const failures: string[] = [];
    manifest.goldens.forEach((name, index) => {
      const min = name.includes("-text-") ? MIN_TEXT_SSIM : MIN_SSIM;
      const { score, failure } = compare(d, doc, index, name, min);
      scores.push(`${name} ${score.toFixed(5)}`);
      if (failure) failures.push(failure);
    });
    release(d);
    console.info(`parity SSIM\n  ${scores.join("\n  ")}`);
    expect(failures).toEqual([]);
  });

  it("draws the cover view like skia-safe", async () => {
    const manifest = JSON.parse(fixture("manifest.json").toString("utf8")) as Manifest;
    const view = JSON.parse(fixture(manifest.cover.album).toString("utf8")) as Album;
    expect(view.spreads.length).toBe(1);
    expect(view.preset.bleedMm).toBe(album().cover?.spec.wrapMm);
    const d = await drawing(manifest);
    // It has text, so text's limit.
    const { score, failure } = compare(d, view, 0, manifest.cover.golden, MIN_TEXT_SSIM);
    release(d);
    console.info(`parity SSIM cover ${score.toFixed(5)}`);
    expect(failure).toBeNull();
  });

  it("shows sample words in the editor only", async () => {
    const manifest = JSON.parse(fixture("manifest.json").toString("utf8")) as Manifest;
    const d = await drawing(manifest);
    const doc = album();
    const index = manifest.goldens.findIndex((n) => n.includes("text-latin"));
    const spread = doc.spreads[index];
    if (!spread) throw new Error("no text spread");
    const drawn = (elements: typeof spread.elements, samples?: number) => {
      const { w, h } = spreadPixels(doc.preset, d.pxPerMm);
      const surface = d.ck.MakeSurface(w, h);
      if (!surface) throw new Error("no CPU surface");
      surface.getCanvas().clear(d.ck.WHITE);
      const shown = { ...doc, spreads: [{ ...spread, elements }] };
      const options = { fonts: d.fonts, samples };
      drawSpread(d.ck, surface.getCanvas(), shown, 0, d.pxPerMm, () => null, options);
      surface.flush();
      const image = surface.makeImageSnapshot();
      const pixels = Buffer.from(rgbaPixels(d.ck, image));
      image.delete();
      surface.delete();
      return pixels;
    };
    const bare = drawn(spread.elements.filter((e) => e.kind !== "text"));
    const samples = spread.elements.map((e) => (e.kind === "text" ? { ...e, sample: true } : e));
    expect(drawn(samples).equals(bare)).toBe(true);
    expect(drawn(samples, 0.5).equals(bare)).toBe(false);
    release(d);
  });
});
