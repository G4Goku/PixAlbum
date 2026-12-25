import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { describe, expect, it } from "vitest";
import { lutColumns, parseCube } from "../src/looks";
import { FIXTURES } from "./canvaskit";

function identity(size: number): string {
  const lines = ['TITLE "identity"', "# a comment", `LUT_3D_SIZE ${size}`];
  for (let b = 0; b < size; b++) {
    for (let g = 0; g < size; g++) {
      for (let r = 0; r < size; r++) {
        lines.push([r, g, b].map((v) => (v / (size - 1)).toFixed(4)).join(" "));
      }
    }
  }
  return lines.join("\n");
}

describe("parseCube", () => {
  it("reads a cube in red-first order", () => {
    const lut = parseCube(identity(3));
    expect(lut.size).toBe(3);
    expect(Array.from(lut.rgb.slice(3, 6))).toEqual([0.5, 0, 0]);
    expect(Array.from(lut.rgb.slice(9, 12))).toEqual([0, 0.5, 0]);
  });

  it("refuses what it cannot read, as Rust does", () => {
    const cases: [string, string][] = [
      ["LUT_1D_SIZE 4", "1D LUTs"],
      ["LUT_3D_SIZE 1", "from 2 to 64"],
      ["LUT_3D_SIZE 65", "from 2 to 64"],
      ["DOMAIN_MAX 2 2 2\nLUT_3D_SIZE 2", "0 to 1"],
      ["LUT_3D_SIZE 2\n0 0", "Line 2 is not a colour."],
      ["LUT_3D_SIZE 2\n0 0 0", "A 2³ LUT has 8 colours; the file has 1."],
      ["0 0 0", "no LUT_3D_SIZE"],
    ];
    for (const [text, want] of cases) expect(() => parseCube(text)).toThrow(want);
  });

  it("reads the built-in looks", () => {
    const dir = resolve(FIXTURES, "../../assets/looks");
    const index = JSON.parse(readFileSync(join(dir, "looks.json"), "utf8")) as { id: string }[];
    expect(index).toHaveLength(6);
    for (const { id } of index) {
      const lut = parseCube(readFileSync(join(dir, `${id}.cube`), "utf8"));
      expect(lut.size, id).toBe(17);
      expect(
        lut.rgb.every((v) => v >= 0 && v <= 1),
        id,
      ).toBe(true);
    }
  });

  it("lays tiles out about square", () => {
    expect([2, 4, 5, 17, 64].map(lutColumns)).toEqual([2, 2, 3, 5, 8]);
  });
});
