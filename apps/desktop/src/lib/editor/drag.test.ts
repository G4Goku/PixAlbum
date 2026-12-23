import { describe, expect, it } from "vitest";
import { dragMove, type MoveDrag } from "./drag";
import { frame, r } from "./testElements";

const base = [frame(1, r(10, 10, 20, 20)), frame(2, r(100, 10, 20, 20), { locked: true })];
const drag = (targets: MoveDrag["targets"]): MoveDrag => ({
  base,
  ids: new Set([1, 2]),
  box: { l: 10, t: 10, r: 30, b: 30 },
  targets,
});
const none = { x: [], y: [] };

describe("dragging elements", () => {
  it("moves the unlocked ones", () => {
    const { elements } = dragMove(drag(none), 5, 7, 1, { snap: true, straight: false });
    expect(elements.map((e) => [e.rect.x, e.rect.y])).toEqual([
      [15, 17],
      [100, 10],
    ]);
  });
  it("snaps to a target within reach, and not with snapping off", () => {
    const g = drag({ x: [{ axis: "x", at: 50, from: 0, to: 100 }], y: [] });
    const snapped = dragMove(g, 19, 0, 2, { snap: true, straight: false });
    expect(snapped.elements[0]?.rect.x).toBe(30);
    expect(snapped.lines).toHaveLength(1);
    const free = dragMove(g, 19, 0, 2, { snap: false, straight: false });
    expect(free.elements[0]?.rect.x).toBe(29);
    expect(free.lines).toEqual([]);
  });
  it("keeps to the larger move when straight", () => {
    const { elements } = dragMove(drag(none), 8, 3, 1, { snap: false, straight: true });
    expect([elements[0]?.rect.x, elements[0]?.rect.y]).toEqual([18, 10]);
  });
});
