import { describe, expect, it } from "vitest";
import type { Guides } from "./guides";
import { elementTargets, joinTargets, pageTargets, snapBox, snapPoint } from "./snap";
import { frame, r } from "./testElements";

const guides: Guides = {
  bleed: { x: -3, y: -3, w: 206, h: 106 },
  trim: { x: 0, y: 0, w: 200, h: 100 },
  safe: [
    { x: 5, y: 5, w: 90, h: 90 },
    { x: 105, y: 5, w: 90, h: 90 },
  ],
  fold: 100,
  gutter: null,
  cover: null,
};

describe("snapping", () => {
  const page = pageTargets(guides);

  it("offers trim, bleed, safe, fold and page centres", () => {
    const xs = page.x.map((l) => l.at).sort((a, b) => a - b);
    expect(xs).toEqual([-3, 0, 5, 50, 95, 100, 105, 150, 195, 200, 203]);
  });

  it("pulls the nearest edge or centre within the tolerance", () => {
    const s = snapBox({ l: 6.5, t: 40, r: 46.5, b: 60 }, page, 2);
    expect(s.dx).toBeCloseTo(-1.5);
    expect(s.dy).toBeCloseTo(0);
    expect(s.lines.map((l) => [l.axis, l.at])).toEqual([
      ["x", 5],
      ["y", 50],
    ]);
  });

  it("leaves a box alone when nothing is close", () => {
    expect(snapBox({ l: 20, t: 20, r: 30, b: 30 }, page, 1)).toEqual({ dx: 0, dy: 0, lines: [] });
  });

  it("snaps to other elements and spans the guide across both", () => {
    const targets = joinTargets(page, elementTargets([frame(1, r(120, 20, 30, 30))], new Set()));
    const s = snapBox({ l: 120.8, t: 60, r: 140.8, b: 80 }, targets, 1, {
      x: ["start"],
      y: [],
    });
    expect(s.dx).toBeCloseTo(-0.8);
    expect(s.lines).toEqual([{ axis: "x", at: 120, from: 20, to: 80 }]);
  });

  it("snaps a point", () => {
    const { p } = snapPoint({ x: 99.4, y: 0.6 }, page, 1);
    expect(p.x).toBeCloseTo(100, 9);
    expect(p.y).toBeCloseTo(0, 9);
  });
});
