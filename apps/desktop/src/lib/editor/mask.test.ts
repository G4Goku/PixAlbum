import { describe, expect, it } from "vitest";
import { blendOf, fadeOf, shapeOf, withBlend, withFadeEdge, withFadeSize, withMask } from "./mask";
import { frame, r, shape } from "./testElements";

describe("masks and blends", () => {
  const plain = frame(1, r(0, 0, 50, 40));

  it("gives a frame a shape and drops a mask that cuts nothing", () => {
    const oval = withMask({ shape: "oval" })(plain);
    expect(oval).toMatchObject({ mask: { shape: "oval" } });
    expect(shapeOf(oval)).toBe("oval");
    expect("mask" in withMask({ shape: "rect" })(oval)).toBe(false);
  });

  it("adds a fade at the new size, keeps its size on another edge, and takes it off", () => {
    const left = withFadeEdge("left")(plain);
    expect(fadeOf(left)).toEqual({ edge: "left", size: 0.4 });
    const wide = withFadeSize(0.7)(left);
    expect(fadeOf(withFadeEdge("edges")(wide))).toEqual({ edge: "edges", size: 0.7 });
    const arch = withMask({ shape: "arch" })(wide);
    const gone = withFadeEdge(null)(arch);
    expect(gone).toMatchObject({ mask: { shape: "arch" } });
    expect(fadeOf(gone)).toBeNull();
    expect(withFadeSize(0.01)(left)).toMatchObject({ mask: { fade: { size: 0.05 } } });
  });

  it("leaves shapes and text without a mask but gives any element a blend", () => {
    const rect = shape(2, r(0, 0, 9, 9), "rectangle");
    expect(withMask({ shape: "oval" })(rect)).toBe(rect);
    expect(withFadeSize(0.5)(plain)).toEqual(plain);
    const multiply = withBlend("multiply")(rect);
    expect(blendOf(multiply)).toBe("multiply");
    expect("blend" in withBlend("normal")(multiply)).toBe(false);
  });
});
