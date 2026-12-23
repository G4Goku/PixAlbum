import { describe, expect, it } from "vitest";
import {
  bounds,
  corners,
  distToSegment,
  elementBox,
  lineEnds,
  normDeg,
  rotateAbout,
  toLocal,
} from "./geometry";
import { r, shape } from "./testElements";

const close = (a: number, b: number) => expect(a).toBeCloseTo(b, 9);

describe("geometry", () => {
  it("turns clockwise on screen (y down)", () => {
    const p = rotateAbout({ x: 10, y: 0 }, { x: 0, y: 0 }, 90);
    close(p.x, 0);
    close(p.y, 10);
  });

  it("finds the corners and box of a rotated rectangle", () => {
    const c = corners(r(0, 0, 20, 10), 90);
    close(c[0].x, 15);
    close(c[0].y, -5);
    const b = bounds(r(0, 0, 20, 10), 90);
    close(b.l, 5);
    close(b.r, 15);
    close(b.t, -5);
    close(b.b, 15);
  });

  it("brings a point into an element's own frame", () => {
    const p = toLocal({ x: 10, y: 15 }, r(0, 0, 20, 10), 90);
    close(p.x, 10);
    close(p.y, 0);
  });

  it("knows where a line runs and how far a point is from it", () => {
    const [a, b] = lineEnds(r(0, 10, 40, 0), 0);
    expect(a).toEqual({ x: 0, y: 10 });
    expect(b).toEqual({ x: 40, y: 10 });
    close(distToSegment({ x: 20, y: 13 }, a, b), 3);
    close(distToSegment({ x: 44, y: 10 }, a, b), 4);
    const box = elementBox(shape(1, r(0, 10, 40, 0), "line"));
    close(box.t, 9.5);
    close(box.b, 10.5);
  });

  it("keeps angles in (-180, 180]", () => {
    expect(normDeg(190)).toBe(-170);
    expect(normDeg(-180)).toBe(180);
    expect(normDeg(-360)).toBe(0);
    expect(normDeg(45)).toBe(45);
  });
});
