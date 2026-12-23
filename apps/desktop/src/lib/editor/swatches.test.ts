import { describe, expect, it } from "vitest";
import { medianCut, type Rgb, toHex } from "./swatches";

const many = (c: Rgb, n: number): Rgb[] => Array.from({ length: n }, () => c);

describe("medianCut", () => {
  it("finds the colours of a picture made of a few", () => {
    const pixels = [
      ...many([200, 30, 30], 60),
      ...many([20, 40, 200], 30),
      ...many([240, 240, 230], 10),
    ];
    const found = medianCut(pixels, 3).map(toHex);
    expect(found).toEqual(["#C81E1E", "#1428C8", "#F0F0E6"]);
  });

  it("never gives more colours than it was asked for or than there are", () => {
    const pixels = [...many([0, 0, 0], 5), ...many([255, 255, 255], 5)];
    expect(medianCut(pixels, 6)).toHaveLength(2);
    expect(medianCut(pixels, 1)).toEqual([[128, 128, 128]]);
    expect(medianCut([], 6)).toEqual([]);
  });

  it("averages similar shades into one swatch", () => {
    const pixels = [
      ...many([100, 100, 100], 4),
      ...many([104, 100, 100], 4),
      ...many([0, 200, 0], 8),
    ];
    const [first, second] = medianCut(pixels, 2);
    expect(first && toHex(first)).toBe("#00C800");
    expect(second && toHex(second)).toBe("#666464");
  });
});
