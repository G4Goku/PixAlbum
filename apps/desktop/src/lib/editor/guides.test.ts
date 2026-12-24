import type { Preset_Serialize as Preset } from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import { spreadGuides } from "./guides";

const book = {
  page: { w: 300, h: 300 },
  pagesPerSpread: 2,
  bleedMm: 5,
  safeMm: 8,
  gutterMm: 6,
} as Preset;

describe("spreadGuides", () => {
  it("gives facing pages a fold, a gutter band and a safe area each", () => {
    const g = spreadGuides(book);
    expect(g.trim).toEqual({ x: 0, y: 0, w: 600, h: 300 });
    expect(g.bleed).toEqual({ x: -5, y: -5, w: 610, h: 310 });
    expect(g.fold).toBe(300);
    expect(g.gutter).toEqual({ x: 294, y: 0, w: 12, h: 300 });
    expect(g.safe).toEqual([
      { x: 8, y: 8, w: 286, h: 284 },
      { x: 306, y: 8, w: 286, h: 284 },
    ]);
  });

  it("gives a single page one safe area and no fold", () => {
    const g = spreadGuides({ ...book, pagesPerSpread: 1 });
    expect(g.fold).toBeNull();
    expect(g.gutter).toBeNull();
    expect(g.safe).toEqual([{ x: 8, y: 8, w: 284, h: 284 }]);
  });
});
