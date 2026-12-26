import { describe, expect, it } from "vitest";
import { foilUniforms } from "../src/foil";
import { ORNAMENTS, ornament, parse, placements, stripTiles } from "../src/ornaments";

describe("ornaments", () => {
  it("reads every ornament to its end", () => {
    for (const o of ORNAMENTS.ornaments) {
      const letters = o.d.replace(/[^A-Za-z]/g, "").length;
      expect(parse(o.d).length, o.id).toBe(letters);
    }
  });

  it("stops at what it does not read, as ornament.rs does", () => {
    expect(parse("M1 2L3 4C1 2 3 4 5 6Z")).toEqual([
      ["M", 1, 2],
      ["L", 3, 4],
      ["C", 1, 2, 3, 4, 5, 6],
      ["Z"],
    ]);
    expect(parse("M1 2Q3 4 5 6")).toEqual([["M", 1, 2]]);
    expect(parse("M1")).toEqual([]);
  });

  it("counts strip tiles like album-doc", () => {
    expect(stripTiles([38, 35], 100, 10)).toBe(9);
    expect(stripTiles([38, 35], 3, 10)).toBe(1);
    expect(stripTiles([4.75, 6], 300, 6)).toBe(63);
    expect(stripTiles([4.75, 6], 300, 0)).toBe(1);
  });

  it("fits art centred and runs strips the whole length", () => {
    const divider = ornament("scroll-divider");
    expect(divider && placements(divider, 100, 100)).toEqual([[0.5, 0.5, 0, 42.5]]);
    const edge = ornament("sprocket-edge");
    if (!edge) throw new Error("no sprocket-edge");
    const tiles = placements(edge, 100, 6);
    const last = tiles[tiles.length - 1];
    expect(last && last[2] + edge.view[0] * last[0]).toBeCloseTo(100, 9);
  });

  it("passes the foil's colours, the size and the seed", () => {
    const u = foilUniforms("gold", 30, 20, 1001);
    expect(u).toHaveLength(15);
    expect(u.slice(12)).toEqual([30, 20, 4]);
  });
});
