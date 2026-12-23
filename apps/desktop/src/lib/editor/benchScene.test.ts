import { describe, expect, it } from "vitest";
import { benchOffset, benchScene } from "./benchScene";
import { isPhotoFrame } from "./photos";
import { frame, r } from "./testElements";

const area = { l: 0, t: 0, r: 315, b: 162 };
const filled = (id: number) => frame(id, r(0, 0, 10, 10), { photo: { id: 1, fp: "x" } });

describe("canvas bench scene", () => {
  it("adds photo frames in a grid until 30 hold a photo", () => {
    const scene = benchScene([filled(4), frame(9, r(0, 0, 5, 5))], [11, 12, 13], area);
    const added = scene.slice(2);
    expect(added).toHaveLength(29);
    expect(added.map((e) => e.id).slice(0, 3)).toEqual([10, 11, 12]);
    expect(added.every((e) => isPhotoFrame(e) && e.photo !== null)).toBe(true);
    expect(added.map((e) => (isPhotoFrame(e) ? e.photo?.id : 0)).slice(0, 3)).toEqual([12, 13, 11]);
    expect(added[0]?.rect).toEqual({ x: 0, y: 0, w: 50, h: 30 });
    expect(added[7]?.rect).toEqual({ x: 53, y: 33, w: 50, h: 30 });
  });
  it("adds nothing to a full spread, or without photos", () => {
    const full = Array.from({ length: 30 }, (_, i) => filled(i + 1));
    expect(benchScene(full, [1], area)).toHaveLength(30);
    expect(benchScene([], [], area)).toEqual([]);
  });
  it("drags in a loop back to the start", () => {
    expect(benchOffset(0)).toEqual({ dx: 0, dy: 0 });
    expect(benchOffset(500).dx).toBeCloseTo(15);
    expect(benchOffset(2000).dx).toBeCloseTo(0);
  });
});
