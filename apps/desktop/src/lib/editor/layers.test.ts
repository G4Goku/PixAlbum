import { describe, expect, it } from "vitest";
import { copies, onto, pasteSteps } from "./create";
import {
  copyGroups,
  dropSpot,
  freshGroup,
  grouped,
  layerRows,
  moveLayers,
  refOf,
  ungrouped,
} from "./layers";
import { frame, r } from "./testElements";

// Back to front: 1, 2 and 3 grouped (group 7), 4, 5.
const stack = [
  frame(1, r(0, 0, 10, 10), { group: 7 }),
  frame(2, r(0, 0, 10, 10), { group: 7 }),
  frame(3, r(0, 0, 10, 10), { group: 7 }),
  frame(4, r(0, 0, 10, 10)),
  frame(5, r(0, 0, 10, 10)),
];
const ids = (order: number[] | null) => order?.join(",");

describe("layer rows", () => {
  it("lists front first, a group once with its members when open", () => {
    expect(layerRows(stack, new Set())).toEqual([
      { kind: "element", id: 5, group: null },
      { kind: "element", id: 4, group: null },
      { kind: "group", group: 7, ids: [3, 2, 1] },
    ]);
    const open = layerRows(stack, new Set([7]));
    expect(open.map(refOf)).toEqual([
      { id: 5 },
      { id: 4 },
      { group: 7 },
      { id: 3 },
      { id: 2 },
      { id: 1 },
    ]);
  });

  it("shows a group where its front-most member is, even when split", () => {
    const split = [
      frame(1, r(0, 0, 1, 1), { group: 2 }),
      frame(9, r(0, 0, 1, 1)),
      frame(3, r(0, 0, 1, 1), { group: 2 }),
    ];
    expect(layerRows(split, new Set()).map(refOf)).toEqual([{ group: 2 }, { id: 9 }]);
  });
});

describe("dropping a layer", () => {
  const rows = layerRows(stack, new Set([7]));
  const loose = rows[0] as (typeof rows)[number];
  const member = rows[4] as (typeof rows)[number]; // element 2

  it("puts loose elements above or below whole groups", () => {
    expect(dropSpot(rows, loose, 2, false)).toEqual({
      target: { group: 7 },
      side: "above",
      gap: 2,
    });
    expect(dropSpot(rows, loose, 2, true)).toEqual({ target: { group: 7 }, side: "below", gap: 6 });
    expect(dropSpot(rows, loose, 3, false)).toEqual({
      target: { group: 7 },
      side: "below",
      gap: 6,
    });
    expect(dropSpot(rows, loose, 1, true)).toEqual({ target: { id: 4 }, side: "below", gap: 2 });
  });

  it("keeps a member among its group", () => {
    expect(dropSpot(rows, member, 3, false)).toEqual({ target: { id: 3 }, side: "above", gap: 3 });
    expect(dropSpot(rows, member, 0, false)).toBeNull();
    expect(dropSpot(rows, member, 2, true)).toBeNull();
  });
});

describe("moving layers", () => {
  it("moves an element above or below another", () => {
    expect(ids(moveLayers(stack, { id: 5 }, { id: 4 }, "below"))).toBe("1,2,3,5,4");
    expect(ids(moveLayers(stack, { id: 4 }, { id: 5 }, "above"))).toBe("1,2,3,5,4");
  });

  it("moves past whole groups and moves groups whole", () => {
    expect(ids(moveLayers(stack, { id: 5 }, { group: 7 }, "below"))).toBe("5,1,2,3,4");
    expect(ids(moveLayers(stack, { id: 5 }, { id: 2 }, "above"))).toBe("1,2,3,5,4");
    expect(ids(moveLayers(stack, { group: 7 }, { id: 5 }, "above"))).toBe("4,5,1,2,3");
  });

  it("reorders members only among their group", () => {
    expect(ids(moveLayers(stack, { id: 1 }, { id: 3 }, "above"))).toBe("2,3,1,4,5");
    expect(moveLayers(stack, { id: 1 }, { id: 5 }, "above")).toBeNull();
  });

  it("does nothing when the order would not change or the target is itself", () => {
    expect(moveLayers(stack, { id: 5 }, { id: 4 }, "above")).toBeNull();
    expect(moveLayers(stack, { group: 7 }, { id: 2 }, "above")).toBeNull();
  });
});

describe("groups", () => {
  it("groups the chosen together where the front-most one was", () => {
    const loose = [
      frame(1, r(0, 0, 1, 1)),
      frame(2, r(0, 0, 1, 1)),
      frame(3, r(0, 0, 1, 1)),
      frame(4, r(0, 0, 1, 1)),
    ];
    expect(grouped(loose, [1, 3])).toEqual({ order: [2, 1, 3, 4], group: 1 });
    expect(grouped(loose, [1])).toBeNull();
    expect(grouped(stack, [1, 2, 3])).toBeNull();
    expect(grouped(stack, [1, 2])?.group).toBe(8);
  });

  it("ungroups, ending groups left with one member", () => {
    expect(ungrouped(stack, [1, 2, 3]).map((e) => e.id)).toEqual([1, 2, 3]);
    expect(ungrouped(stack, [1]).map((e) => e.id)).toEqual([1]);
    const pair = stack.slice(1, 3);
    expect(ungrouped(pair, [2]).map((e) => [e.id, e.group])).toEqual([
      [2, null],
      [3, null],
    ]);
    expect(ungrouped(stack, [4])).toEqual([]);
  });

  it("gives copied groups new ids and lone members none", () => {
    expect(freshGroup(stack)).toBe(8);
    expect(copyGroups(stack, stack)).toEqual(new Map([[7, 8]]));
    expect(copyGroups(stack.slice(0, 1), stack)).toEqual(new Map([[7, null]]));
    const made = copies(stack, 5, stack);
    expect(made.map((e) => e.group)).toEqual([8, 8, 8, null, null]);
    expect(made.every((e) => e.id === 0 && !e.locked)).toBe(true);
    expect(made[0]?.rect.x).toBe(5);
  });
});

describe("pasting onto a spread", () => {
  const box = { l: 0, t: 0, r: 100, b: 50 };
  it("leaves elements that touch the spread where they are", () => {
    const near = [frame(1, r(90, 40, 30, 30)), frame(2, r(300, 300, 10, 10))];
    expect(onto(near, box).map((e) => e.rect.x)).toEqual([90, 300]);
  });
  it("moves elements off the spread to its middle, together", () => {
    const far = [frame(1, r(300, 300, 10, 10)), frame(2, r(320, 300, 10, 10))];
    expect(onto(far, box).map((e) => [e.rect.x, e.rect.y])).toEqual([
      [35, 20],
      [55, 20],
    ]);
  });
});

describe("pasting again", () => {
  it("keeps the place on another spread, then steps", () => {
    expect(pasteSteps("a/1", { at: "a/1", steps: 0 }, "a/2")).toBe(0);
    expect(pasteSteps("a/1", { at: "a/2", steps: 0 }, "a/2")).toBe(1);
    expect(pasteSteps("a/1", { at: "a/2", steps: 1 }, "a/2")).toBe(2);
  });
  it("steps on the spread the elements came from", () => {
    expect(pasteSteps("a/1", { at: "a/1", steps: 0 }, "a/1")).toBe(1);
    expect(pasteSteps("a/1", { at: "a/2", steps: 3 }, "a/1")).toBe(1);
    expect(pasteSteps(null, null, "b/1")).toBe(0);
  });
});
