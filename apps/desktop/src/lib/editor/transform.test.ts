import { describe, expect, it } from "vitest";
import { corners, lineEnds, rectOf } from "./geometry";
import { frame, r, shape } from "./testElements";
import { lineBetween, moveLineEnd, resizeRect, rotateGroup, scaleGroup } from "./transform";

const plain = { ratio: false, centred: false };
const near = (a: number, b: number) => expect(a).toBeCloseTo(b, 9);

describe("resizing", () => {
  it("moves the dragged edge and keeps the opposite one", () => {
    expect(resizeRect(r(10, 10, 100, 50), 0, "e", { x: 150, y: 999 }, plain)).toEqual(
      r(10, 10, 140, 50),
    );
    expect(resizeRect(r(10, 10, 100, 50), 0, "nw", { x: 0, y: 0 }, plain)).toEqual(
      r(0, 0, 110, 60),
    );
  });

  it("never goes below the smallest size or flips", () => {
    const out = resizeRect(r(10, 10, 100, 50), 0, "e", { x: -500, y: 0 }, plain);
    expect(out.w).toBe(1);
    expect(out.x).toBe(10);
  });

  it("keeps the ratio with Shift and grows from the centre with Alt", () => {
    const ratio = resizeRect(
      r(0, 0, 100, 50),
      0,
      "se",
      { x: 200, y: 60 },
      { ...plain, ratio: true },
    );
    expect(ratio).toEqual(r(0, 0, 200, 100));
    const edge = resizeRect(r(0, 0, 100, 50), 0, "e", { x: 200, y: 0 }, { ...plain, ratio: true });
    expect(edge).toEqual(r(0, -25, 200, 100));
    const centred = resizeRect(
      r(0, 0, 100, 50),
      0,
      "e",
      { x: 110, y: 0 },
      { ...plain, centred: true },
    );
    expect(centred).toEqual(r(-10, 0, 120, 50));
  });

  it("keeps the opposite corner of a rotated element still", () => {
    const start = r(0, 0, 100, 50);
    const before = corners(start, 30);
    const handle = before[2]; // bottom-right
    const out = resizeRect(start, 30, "se", { x: handle.x + 10, y: handle.y + 20 }, plain);
    const after = corners(out, 30);
    near(after[0].x, before[0].x);
    near(after[0].y, before[0].y);
  });
});

describe("groups and lines", () => {
  it("scales elements with the box around them", () => {
    const [a, b] = scaleGroup(
      [frame(1, r(0, 0, 50, 50)), frame(2, r(50, 50, 50, 50))],
      { l: 0, t: 0, r: 100, b: 100 },
      { l: 0, t: 0, r: 200, b: 100 },
    );
    expect(a?.rect).toEqual(r(0, 0, 100, 50));
    expect(b?.rect).toEqual(r(100, 50, 100, 50));
  });

  it("turns elements about a pivot", () => {
    const [a] = rotateGroup([frame(1, r(90, -5, 20, 10))], { x: 0, y: 0 }, 90);
    near(a?.rect.x ?? 0, -10);
    near(a?.rect.y ?? 0, 95);
    expect(a?.rotation).toBe(90);
  });

  it("builds and moves lines by their ends", () => {
    const { rect, rotation } = lineBetween({ x: 0, y: 0 }, { x: 0, y: 30 }, 0);
    near(rect.w, 30);
    expect(rotation).toBe(90);
    const moved = moveLineEnd(shape(1, r(0, 0, 40, 0), "line"), 1, { x: 0, y: 40 });
    const [p, q] = lineEnds(rectOf(moved), moved.rotation ?? 0);
    near(p.x, 0);
    near(p.y, 0);
    near(q.x, 0);
    near(q.y, 40);
  });
});
