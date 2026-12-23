import type { Spread_Serialize as Spread } from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import { levelFor, photoNeeds } from "./needs";

const frame = (id: number, photo: number, w: number, zoom = 1, hidden = false) => ({
  kind: "photo" as const,
  id,
  rect: { x: 0, y: 0, w, h: w / 2 },
  rotation: 0,
  photo: { id: photo, fp: "" },
  crop: { cx: 0.5, cy: 0.5, zoom },
  border: null,
  radiusMm: 0,
  opacity: 1,
  shadow: null,
  locked: false,
  hidden,
  group: null,
});

describe("photo sizes", () => {
  it("picks the smallest cached size that is large enough", () => {
    expect(levelFor(10)).toBe(256);
    expect(levelFor(256)).toBe(256);
    expect(levelFor(257)).toBe(512);
    expect(levelFor(5000)).toBe(2048);
  });

  it("asks for each photo at its largest use, counting crop zoom", () => {
    const spread = {
      id: 1,
      background: { kind: "color", color: "#FFFFFF" },
      elements: [frame(2, 7, 100), frame(3, 7, 40, 2), frame(4, 9, 50, 1, true)],
    } as Spread;
    const needs = photoNeeds(spread, { w: 600, h: 300, bleed: 5 }, 2);
    expect(needs.get(7)).toBe(100 * 1.5 * 2);
    expect(needs.has(9)).toBe(false);
  });
});
