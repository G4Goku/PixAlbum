import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { ornament } from "@pixalbum/renderer";
import { describe, expect, it } from "vitest";
import { newElement } from "./create";
import type { Box } from "./geometry";
import { finishOf, newOrnament, ornamentName, ornamentSize, withFinish } from "./ornaments";
import { lookOf, withLook } from "./style";

const pages: Box[] = [
  { l: 0, t: 0, r: 300, b: 300 },
  { l: 300, t: 0, r: 600, b: 300 },
];

const get = (id: string) => {
  const o = ornament(id);
  if (!o) throw new Error(id);
  return o;
};

describe("new ornaments", () => {
  it("go in the middle of the right page in gold foil", () => {
    const e = newOrnament(get("lotus-mandala"), pages);
    expect(e).toMatchObject({
      kind: "shape",
      shape: "ornament",
      ornament: "lotus-mandala",
      fill: "#C9A24A",
      foil: "gold",
      rect: { x: 425, y: 125, w: 50, h: 50 },
    });
  });

  it("land centred where they are dropped, sized for that page", () => {
    const e = newOrnament(get("lotus-mandala"), pages, { x: 100, y: 80 });
    expect(e.rect).toEqual({ x: 75, y: 55, w: 50, h: 50 });
  });

  it("are smaller on small pages, wide for dividers, page-long for strips", () => {
    const small = { l: 0, t: 0, r: 80, b: 60 };
    expect(ornamentSize(get("sun-mandala"), small)).toEqual({ w: 27, h: 27 });
    const divider = ornamentSize(get("scroll-divider"), pages[0] as Box);
    expect(divider.w).toBeCloseTo(180, 6);
    expect(divider.h).toBeCloseTo(27, 6);
    expect(ornamentSize(get("film-35mm"), pages[0] as Box)).toEqual({ w: 240, h: 35 });
  });

  it("make film strips flat film-black", () => {
    const e = newOrnament(get("film-35mm"), pages);
    expect(e).toMatchObject({ fill: "#151417" });
    expect("foil" in e).toBe(false);
    expect(finishOf(e)).toBe("colour");
  });

  it("are named after their art", () => {
    expect(ornamentName("leaf-wreath")).toBe("Leaf wreath");
    expect(ornamentName("dragon")).toBe("Ornament");
  });
});

describe("finishes", () => {
  it("foil a shape, filling an empty one with the foil's middle colour", () => {
    const rect = { x: 0, y: 0, w: 10, h: 10 };
    const empty = { ...newElement("rect", rect), fill: null } as Element;
    const gold = withFinish("silver")(empty);
    expect(gold).toMatchObject({ foil: "silver", fill: "#B8BEC2" });
    const flat = withFinish("colour")(gold);
    expect("foil" in flat).toBe(false);
    expect(flat).toMatchObject({ fill: "#B8BEC2" });
    const line = withFinish("gold")(newElement("line", rect));
    expect(line).toMatchObject({ foil: "gold", fill: null });
    const text = newElement("text", rect);
    expect(withFinish("gold")(text)).toBe(text);
  });

  it("go with Copy style to shapes, and an ornament stays filled", () => {
    const rect = { x: 0, y: 0, w: 10, h: 10 };
    const foiled = withFinish("roseGold")(newElement("ellipse", rect));
    const ornamentEl = newOrnament(get("vine-corner"), pages);
    expect(withLook(ornamentEl, lookOf(foiled))).toMatchObject({ foil: "roseGold" });
    const unfilled = { ...newElement("rect", rect), fill: null } as Element;
    const pasted = withLook(ornamentEl, lookOf(unfilled));
    expect(pasted).toMatchObject({ fill: "#C9A24A" });
    expect("foil" in pasted).toBe(false);
  });
});
