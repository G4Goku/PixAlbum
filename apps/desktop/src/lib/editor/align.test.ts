import { describe, expect, it } from "vitest";
import { alignBox, alignTo, distribute, restack, subject } from "./align";
import { frame, r, shape } from "./testElements";

const left = { l: 0, t: 0, r: 100, b: 100 };
const right = { l: 100, t: 0, r: 200, b: 100 };
const pages = [left, right];

describe("align and distribute", () => {
  const a = frame(1, r(10, 10, 20, 20));
  const b = frame(2, r(50, 40, 30, 10));

  it("aligns several elements to the box around them", () => {
    const to = alignBox([a, b], pages);
    expect(to).toEqual({ l: 10, t: 10, r: 80, b: 50 });
    const [x, y] = alignTo([a, b], "right", to ?? left);
    expect(x?.rect.x).toBe(60);
    expect(y?.rect.x).toBe(50);
    const [, m] = alignTo([a, b], "middle", to ?? left);
    expect(m?.rect.y).toBe(25);
  });

  it("aligns one element to its page", () => {
    const one = frame(3, r(120, 10, 20, 20));
    expect(alignBox([one], pages)).toEqual(right);
    expect(alignTo([one], "center", right)[0]?.rect.x).toBe(140);
  });

  it("spaces elements evenly, keeping the outermost", () => {
    const items = [
      frame(1, r(0, 0, 10, 10)),
      frame(2, r(70, 0, 10, 10)),
      frame(3, r(15, 0, 20, 10)),
    ];
    const out = distribute(items, "x");
    expect(out.map((e) => e.rect.x)).toEqual([0, 70, 30]);
  });
});

describe("stacking", () => {
  const order = [1, 2, 3, 4];
  it("moves one step or to the end", () => {
    expect(restack(order, new Set([2]), "forward")).toEqual([1, 3, 2, 4]);
    expect(restack(order, new Set([3, 4]), "forward")).toEqual(order);
    expect(restack(order, new Set([3]), "backward")).toEqual([1, 3, 2, 4]);
    expect(restack(order, new Set([1, 3]), "front")).toEqual([2, 4, 1, 3]);
    expect(restack(order, new Set([4]), "back")).toEqual([4, 1, 2, 3]);
  });

  it("names elements in labels", () => {
    expect(subject([frame(1, r(0, 0, 1, 1))])).toBe("the photo frame");
    expect(subject([shape(1, r(0, 0, 1, 0), "line")])).toBe("the line");
    expect(subject([shape(1, r(0, 0, 1, 1), "ellipse")])).toBe("the ellipse");
    expect(subject([shape(1, r(0, 0, 1, 1), "rectangle")])).toBe("the rectangle");
    expect(subject([frame(1, r(0, 0, 1, 1)), frame(2, r(0, 0, 1, 1))])).toBe("2 elements");
  });
});
