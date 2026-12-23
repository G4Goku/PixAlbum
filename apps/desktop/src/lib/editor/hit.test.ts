import { describe, expect, it } from "vitest";
import { hitElement, marqueeIds, withGroups } from "./hit";
import { frame, r, shape } from "./testElements";

describe("hit testing", () => {
  const back = frame(1, r(0, 0, 100, 100));
  const front = frame(2, r(50, 50, 100, 100));
  const turned = frame(3, r(200, 0, 100, 20), { rotation: 90 });
  const line = shape(4, r(0, 200, 100, 0), "line");
  const ellipse = shape(5, r(300, 200, 100, 100), "ellipse");

  it("picks the front-most element under the pointer", () => {
    const all = [back, front];
    expect(hitElement(all, { x: 75, y: 75 }, 0)?.id).toBe(2);
    expect(hitElement(all, { x: 25, y: 25 }, 0)?.id).toBe(1);
    expect(hitElement(all, { x: 175, y: 175 }, 0)).toBeNull();
  });

  it("follows rotation, lines and ellipses", () => {
    expect(hitElement([turned], { x: 250, y: 50 }, 0)?.id).toBe(3);
    expect(hitElement([turned], { x: 210, y: 10 }, 0)).toBeNull();
    expect(hitElement([line], { x: 50, y: 202 }, 3)?.id).toBe(4);
    expect(hitElement([line], { x: 50, y: 205 }, 3)).toBeNull();
    expect(hitElement([ellipse], { x: 350, y: 250 }, 0)?.id).toBe(5);
    expect(hitElement([ellipse], { x: 305, y: 205 }, 0)).toBeNull();
  });

  it("skips hidden and locked elements", () => {
    const hidden = frame(6, r(0, 0, 10, 10), { hidden: true });
    const locked = frame(7, r(0, 0, 10, 10), { locked: true });
    expect(hitElement([back, hidden, locked], { x: 5, y: 5 }, 0)?.id).toBe(1);
  });

  it("selects what a marquee touches, and whole groups", () => {
    expect(marqueeIds([back, front, line], { l: 90, t: 90, r: 120, b: 120 })).toEqual([1, 2]);
    const a = frame(8, r(0, 0, 5, 5), { group: 8 });
    const b = frame(9, r(10, 0, 5, 5), { group: 8 });
    expect(withGroups([back, a, b], [9])).toEqual([8, 9]);
    expect(withGroups([back, a, b], [1])).toEqual([1]);
  });
});
