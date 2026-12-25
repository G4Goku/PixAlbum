import type { Preset_Serialize as Preset } from "@pixalbum/bindings";
import { beforeEach, describe, expect, it } from "vitest";
import { useReflow } from "./reflow";

const square: Preset = {
  id: "square-12",
  name: "12 × 12 square",
  group: "square",
  binding: "layflat",
  page: { w: 304.8, h: 304.8 },
  pagesPerSpread: 2,
  bleedMm: 5,
  safeMm: 8,
  gutterMm: 6,
  dpi: 300,
  color: "srgb",
  file: { kind: "jpeg", quality: 98 },
  naming: "{album}_{spread:02}",
  unit: "in",
};
const small: Preset = {
  ...square,
  id: "square-8",
  name: "8 × 8 square",
  page: { w: 203.2, h: 203.2 },
};
const flush: Preset = { ...square, id: "square-12-flush", name: "12 × 12 flush mount" };

describe("reflow store", () => {
  beforeEach(() => {
    useReflow.getState().close();
    useReflow.getState().start({ id: "a1", name: "Anu & Rahul", preset: square });
  });

  it("names the copy after the size picked, until the user types a name", () => {
    const r = useReflow.getState;
    expect(r().name).toBe("Anu & Rahul");
    r().pick(small);
    expect(r().name).toBe("Anu & Rahul, 8 × 8 square");
    r().setName("Parents' book");
    r().pick({ ...small, id: "square-8-press", name: "8 × 8 press book" });
    expect(r().name).toBe("Parents' book");
  });

  it("never picks the album's own size", () => {
    useReflow.getState().pick(flush);
    expect(useReflow.getState().preset).toBeNull();
  });

  it("says copies need the app outside it, and closes clean", async () => {
    const r = useReflow.getState;
    r().pick(small);
    await r().run();
    expect(r().error).toContain("desktop app");
    r().close();
    expect(r().source).toBeNull();
    expect(r().preset).toBeNull();
  });
});
