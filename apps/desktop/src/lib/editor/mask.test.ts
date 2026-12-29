import { describe, expect, it } from "vitest";
import {
  blendOf,
  brushOf,
  fadeOf,
  shapeOf,
  softEdged,
  withBlend,
  withBrush,
  withBrushSize,
  withFadeEdge,
  withFadeSize,
  withMask,
} from "./mask";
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

  it("adds a brush edge, keeps it through other changes, sizes it and takes it off", () => {
    const brushed = withBrush(true)(plain);
    expect(brushOf(brushed)).toEqual({ size: 0.3 });
    expect(softEdged(brushed)).toBe(true);
    const oval = withMask({ shape: "oval" })(withBrushSize(0.8)(brushed));
    expect(oval).toMatchObject({ mask: { shape: "oval", brush: { size: 0.8 } } });
    expect(brushOf(withBrush(true)(oval))).toEqual({ size: 0.8 });
    expect(withBrushSize(2)(brushed)).toMatchObject({ mask: { brush: { size: 1 } } });
    expect("mask" in withBrush(false)(brushed)).toBe(false);
    expect(withBrushSize(0.5)(plain)).toEqual(plain);
    expect(softEdged(plain)).toBe(false);
  });

  it("fades a shape too, but not a line", () => {
    const rect = shape(2, r(0, 0, 9, 9), "rectangle");
    const soft = withFadeSize(1)(withFadeEdge("sides")(rect));
    expect(soft).toMatchObject({ fade: { edge: "sides", size: 1 } });
    expect(softEdged(soft)).toBe(true);
    expect("fade" in withFadeEdge(null)(soft)).toBe(false);
    const line = shape(3, r(0, 0, 9, 0), "line");
    expect(withFadeEdge("left")(line)).toBe(line);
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
