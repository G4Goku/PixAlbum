import type { Preset_Serialize as Preset } from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import {
  checkCustomSize,
  copyName,
  customPreset,
  dropTarget,
  groupPresets,
  insertPosition,
  moveChanges,
  pageSize,
  sameSize,
  selectRange,
  sizeText,
  spreadAspect,
  spreadSize,
  spreadsText,
  stepTarget,
} from "./album";

const square12: Preset = {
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

const sheet: Preset = {
  ...square12,
  id: "sheet-12x36",
  group: "sheet",
  binding: "sheet",
  page: { w: 457.2, h: 304.8 },
};

describe("copies at another size", () => {
  it("knows the album's own size, whatever the preset's id or binding", () => {
    expect(sameSize(square12, { ...square12, id: "square-12-flush", binding: "flushMount" })).toBe(
      true,
    );
    expect(sameSize(square12, sheet)).toBe(false);
    expect(sameSize(square12, { ...square12, pagesPerSpread: 1 })).toBe(false);
  });

  it("names a copy after the album and the size", () => {
    expect(copyName("Anu & Rahul", square12)).toBe("Anu & Rahul, 12 × 12 square");
  });
});

describe("sizes", () => {
  it("shows sizes in the preset's unit without trailing zeros", () => {
    expect(pageSize(square12)).toBe("12 × 12 in");
    expect(spreadSize(square12)).toBe("24 × 12 in");
    expect(spreadSize(sheet)).toBe("36 × 12 in");
    expect(sizeText(210, 297, "mm")).toBe("210 × 297 mm");
    expect(sizeText(305, 305, "cm")).toBe("30.5 × 30.5 cm");
  });

  it("gives the spread's shape", () => {
    expect(spreadAspect(square12)).toBe(2);
    expect(spreadAspect(sheet)).toBe(3);
    expect(spreadAspect({ ...square12, pagesPerSpread: 1 })).toBe(1);
  });

  it("groups presets in a fixed order and skips empty groups", () => {
    const custom = { ...square12, id: "custom-1", group: "custom" as const };
    const groups = groupPresets([custom, sheet, square12]);
    expect(groups.map(([g, list]) => [g, list.length])).toEqual([
      ["square", 1],
      ["sheet", 1],
      ["custom", 1],
    ]);
  });

  it("counts spreads", () => {
    expect(spreadsText(1)).toBe("1 spread");
    expect(spreadsText(15)).toBe("15 spreads");
  });
});

describe("custom sizes", () => {
  it("builds a preset in millimetres with the binding's margins", () => {
    const p = customPreset({
      name: " Lab 11×17 ",
      w: 11,
      h: 17,
      unit: "in",
      binding: "pressBook",
      pagesPerSpread: 2,
    });
    expect(p.page).toEqual({ w: 279.4, h: 431.8 });
    expect([p.bleedMm, p.safeMm, p.gutterMm]).toEqual([3, 6, 12]);
    expect(p.group).toBe("custom");
    expect(p.name).toBe("Lab 11×17");
  });

  it("names an unnamed size after its dimensions", () => {
    const p = customPreset({
      name: "",
      w: 30,
      h: 30,
      unit: "cm",
      binding: "layflat",
      pagesPerSpread: 2,
    });
    expect(p.name).toBe("30 × 30 cm custom");
  });

  it("refuses sizes that cannot be printed", () => {
    const base = {
      name: "",
      unit: "mm" as const,
      binding: "sheet" as const,
      pagesPerSpread: 1 as const,
    };
    expect(checkCustomSize({ ...base, w: 300, h: 300 })).toBeNull();
    expect(checkCustomSize({ ...base, w: 10, h: 300 })).toBe(
      "Pages can be 25 to 1500 mm on each side.",
    );
    expect(checkCustomSize({ ...base, w: Number.NaN, h: 300 })).not.toBeNull();
    expect(checkCustomSize({ ...base, unit: "in", w: 70, h: 12 })).toBe(
      "Pages can be 1 to 59 in on each side.",
    );
  });
});

describe("selection and moves", () => {
  const order = [10, 11, 12, 13, 14];

  it("selects a range from the anchor either way", () => {
    expect(selectRange(order, 11, 13)).toEqual([11, 12, 13]);
    expect(selectRange(order, 13, 11)).toEqual([11, 12, 13]);
    expect(selectRange(order, null, 12)).toEqual([12]);
    expect(selectRange(order, 99, 12)).toEqual([12]);
  });

  it("adds after the last selected spread, else at the end", () => {
    expect(insertPosition(order, [11, 13])).toBe(4);
    expect(insertPosition(order, [])).toBe(5);
  });

  it("steps a block left and right and stops at the ends", () => {
    expect(stepTarget(order, [11, 12], 1)).toBe(2);
    expect(stepTarget(order, [11, 12], -1)).toBe(0);
    expect(stepTarget(order, [10], -1)).toBeNull();
    expect(stepTarget(order, [13, 14], 1)).toBeNull();
    expect(stepTarget(order, [], 1)).toBeNull();
  });

  it("gathers scattered spreads at an end instead of refusing", () => {
    expect(stepTarget(order, [10, 12], -1)).toBe(0);
    expect(moveChanges(order, [10, 12], 0)).toBe(true);
  });

  it("turns a drop gap into the position of the first moved spread", () => {
    // Dragging 11 into the gap before 14 puts it after 13.
    expect(dropTarget(order, [11], 4)).toBe(3);
    expect(dropTarget(order, [11, 12], 0)).toBe(0);
    expect(dropTarget(order, [10], 5)).toBe(4);
  });

  it("knows when a move changes nothing", () => {
    expect(moveChanges(order, [11], 1)).toBe(false);
    expect(moveChanges(order, [11], dropTarget(order, [11], 2))).toBe(false);
    expect(moveChanges(order, [11], 3)).toBe(true);
  });
});
