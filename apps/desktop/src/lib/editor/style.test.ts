import { describe, expect, it } from "vitest";
import { cornersOf, hasCorners, lookOf, withCorners, withLook } from "./style";
import { frame, r, shape, text } from "./testElements";

const shadow = { dxMm: 1, dyMm: 2, blurMm: 3, color: "#000000", opacity: 0.4 };

describe("copy and paste style", () => {
  const styled = frame(1, r(0, 0, 50, 40), {
    opacity: 0.8,
    shadow,
    radiusMm: 4,
    border: { widthMm: 1.5, color: "#FFFFFF" },
  });

  it("takes how a frame looks onto a rectangle, not where it is", () => {
    const rect = shape(2, r(100, 100, 20, 20), "rectangle");
    const out = withLook(rect, lookOf(styled));
    expect(out).toMatchObject({
      id: 2,
      rect: { x: 100, y: 100, w: 20, h: 20 },
      opacity: 0.8,
      shadow,
      radiusMm: 4,
      stroke: { widthMm: 1.5, color: "#FFFFFF" },
      fill: "#D9D6D0",
    });
  });

  it("gives ellipses no corners and lines no fill, and keeps a line's outline", () => {
    const ellipse = withLook(shape(3, r(0, 0, 9, 9), "ellipse"), lookOf(styled));
    expect(ellipse).toMatchObject({ radiusMm: 0, stroke: { widthMm: 1.5 } });
    const line = shape(4, r(0, 0, 9, 0), "line");
    const plain = withLook(line, lookOf(frame(5, r(0, 0, 1, 1))));
    expect(plain).toMatchObject({ stroke: { widthMm: 1 }, fill: null });
    const filled = withLook(
      line,
      lookOf(shape(6, r(0, 0, 1, 1), "rectangle", { fill: "#123456" })),
    );
    expect(filled).toMatchObject({ fill: null });
  });

  it("moves text style only between text boxes", () => {
    const fancy = text(7, r(0, 0, 9, 9), { font: "Lora", sizePt: 30, italic: true, shadow });
    const plain = text(8, r(5, 5, 9, 9), { text: "Other words" });
    expect(withLook(plain, lookOf(fancy))).toMatchObject({
      text: "Other words",
      font: "Lora",
      sizePt: 30,
      italic: true,
      shadow,
      rect: { x: 5, y: 5 },
    });
    const onFrame = withLook(frame(9, r(0, 0, 9, 9)), lookOf(fancy));
    expect(onFrame).not.toHaveProperty("font");
    expect(onFrame).toMatchObject({ shadow, radiusMm: 0 });
  });

  it("gives a photo's adjustments to photo frames only", () => {
    const warm = {
      exposure: 0.5,
      contrast: 0,
      warmth: 30,
      saturation: 0,
      mono: false,
      look: "sepia",
      lookAmount: 60,
    };
    const look = lookOf(frame(5, r(0, 0, 9, 9), { adjust: warm }));
    const other = withLook(frame(6, r(0, 0, 9, 9)), look);
    expect(other).toMatchObject({ adjust: warm });
    expect(other.kind === "photo" && other.adjust).not.toBe(warm);
    expect(withLook(shape(7, r(0, 0, 9, 9), "rectangle"), look)).not.toHaveProperty("adjust");
    const cleared = withLook(frame(8, r(0, 0, 9, 9), { adjust: warm }), lookOf(styled));
    expect(cleared).not.toHaveProperty("adjust");
  });

  it("gives a frame's mask to photo frames only and its blend to anything", () => {
    const mask = { shape: "arch" as const, fade: { edge: "bottom" as const, size: 0.4 } };
    const look = lookOf(frame(12, r(0, 0, 9, 9), { mask, blend: "multiply" }));
    const other = withLook(frame(13, r(0, 0, 9, 9)), look);
    expect(other).toMatchObject({ mask, blend: "multiply" });
    expect(other.kind === "photo" && other.mask).not.toBe(mask);
    const rect = withLook(shape(14, r(0, 0, 9, 9), "rectangle"), look);
    expect(rect).toMatchObject({ blend: "multiply" });
    expect(rect).not.toHaveProperty("mask");
    const cleared = withLook(other, lookOf(styled));
    expect(cleared).not.toHaveProperty("mask");
    expect(cleared).not.toHaveProperty("blend");
  });

  it("sets one radius or four, and copies them with the style", () => {
    const cut = withCorners([8, 0, 8, 0])(styled);
    expect(cornersOf(styled)).toEqual([4, 4, 4, 4]);
    expect(cornersOf(cut)).toEqual([8, 0, 8, 0]);
    const rect = withLook(shape(20, r(0, 0, 9, 9), "rectangle"), lookOf(cut));
    expect(rect).toMatchObject({ cornersMm: [8, 0, 8, 0] });
    const same = withCorners(null, 3)(cut);
    expect(same).toMatchObject({ radiusMm: 3 });
    expect(same).not.toHaveProperty("cornersMm");
    expect(withLook(cut, lookOf(styled))).not.toHaveProperty("cornersMm");
    const ellipse = shape(21, r(0, 0, 9, 9), "ellipse");
    expect(withCorners([1, 1, 1, 1])(ellipse)).toBe(ellipse);
  });

  it("copies a shape's fade to shapes only", () => {
    const fade = { edge: "bottom" as const, size: 0.5 };
    const look = lookOf(shape(22, r(0, 0, 9, 9), "rectangle", { fade }));
    expect(withLook(shape(23, r(0, 0, 9, 9), "ellipse"), look)).toMatchObject({ fade });
    expect(withLook(frame(24, r(0, 0, 9, 9)), look)).not.toHaveProperty("fade");
    expect(withLook(shape(25, r(0, 0, 9, 0), "line"), look)).not.toHaveProperty("fade");
  });

  it("copies values, not references", () => {
    const look = lookOf(styled);
    const out = withLook(frame(10, r(0, 0, 1, 1)), look);
    expect(out.shadow).not.toBe(styled.shadow);
    expect(hasCorners(out)).toBe(true);
    expect(hasCorners(text(11, r(0, 0, 1, 1)))).toBe(false);
  });
});
