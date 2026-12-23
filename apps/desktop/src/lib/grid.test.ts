import { describe, expect, it } from "vitest";
import { fitBox, gridLayout, idsInRows } from "./grid";

describe("gridLayout", () => {
  it("fits whole columns and stretches cells to the width", () => {
    expect(gridLayout(1000, 168, 50, 6)).toEqual({ columns: 5, cell: 195, rows: 10 });
    expect(gridLayout(1000, 320, 3, 6)).toEqual({ columns: 3, cell: 329, rows: 1 });
  });

  it("keeps one column in a narrow window and no rows when empty", () => {
    expect(gridLayout(80, 168, 4, 6)).toEqual({ columns: 1, cell: 80, rows: 4 });
    expect(gridLayout(1000, 168, 0, 6).rows).toBe(0);
  });
});

describe("idsInRows", () => {
  it("takes whole rows", () => {
    expect(idsInRows([1, 2, 3, 4, 5, 6, 7], 3, 1, 2)).toEqual([4, 5, 6, 7]);
  });
});

describe("fitBox", () => {
  it("fits landscape, portrait and square photos", () => {
    expect(fitBox(1500, 120)).toEqual({ width: 120, height: 80 });
    expect(fitBox(666, 120)).toEqual({ width: 80, height: 120 });
    expect(fitBox(1000, 120)).toEqual({ width: 120, height: 120 });
    // A portrait in a cell that keeps a row free for the stars.
    expect(fitBox(666, 120, 100)).toEqual({ width: 67, height: 100 });
    expect(fitBox(1500, 120, 100)).toEqual({ width: 120, height: 80 });
    expect(fitBox(1500, 160, 100)).toEqual({ width: 150, height: 100 });
  });
});
