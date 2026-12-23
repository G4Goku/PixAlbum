import { describe, expect, it } from "vitest";
import { photoPlacement } from "../src/placement";
import { fixture } from "./canvaskit";

interface CropCase {
  image: [number, number];
  frame: [number, number];
  crop: { cx: number; cy: number; zoom: number };
  expect: [number, number, number, number];
}

describe("photoPlacement", () => {
  it("matches the Rust renderer on every shared crop case", () => {
    const cases = JSON.parse(fixture("crop-cases.json").toString("utf8")) as CropCase[];
    expect(cases.length).toBeGreaterThan(5);
    for (const c of cases) {
      const p = photoPlacement(c.image[0], c.image[1], c.frame[0], c.frame[1], c.crop);
      const got = [p.x, p.y, p.w, p.h];
      got.forEach((v, i) => {
        expect(v).toBeCloseTo(c.expect[i] ?? Number.NaN, 9);
      });
    }
  });

  it("treats missing crop numbers as the defaults", () => {
    const p = photoPlacement(600, 400, 100, 100, { cx: null, cy: null, zoom: null });
    expect(p).toEqual({ x: -25, y: 0, w: 150, h: 100 });
  });
});
