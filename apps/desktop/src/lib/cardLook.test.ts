import { describe, expect, it } from "vitest";
import { clipCss, fadeCss, radiusCss } from "./cardLook";

describe("a card's effects in CSS", () => {
  it("fades from one side, two or all", () => {
    expect(fadeCss(null)).toBeUndefined();
    expect(fadeCss({ edge: "left", size: 0.4 })).toBe(
      "linear-gradient(to right, transparent, black 40%)",
    );
    const sides = "linear-gradient(to right, transparent, black 25%, black 75%, transparent)";
    expect(fadeCss({ edge: "sides", size: 0.5 })).toBe(sides);
    expect(fadeCss({ edge: "edges", size: 0.5 })).toBe(
      `${sides}, ${sides.replace("right", "bottom")}`,
    );
  });

  it("cuts curved outlines", () => {
    expect(clipCss("rect")).toBeUndefined();
    const lens = clipCss("lens") ?? "";
    // The corners come in by 30 % and the sides touch the box halfway down.
    expect(lens).toContain("polygon(30% 100%");
    expect(lens).toContain("0% 50%");
    expect(lens).toContain("100% 50%");
    expect(clipCss("roundLeft")).toContain("100% 0%, 100% 100%");
    expect(clipCss("wave")).toMatch(/^polygon\(0% 0%.*100% 100%, 0% 100%\)$/);
  });

  it("rounds all corners or each", () => {
    expect(radiusCss(0, null, 200)).toBeUndefined();
    expect(radiusCss(4, null, 200)).toBe("2cqh");
    expect(radiusCss(4, [10, 0, 0, 20], 200)).toBe("5cqh 0cqh 0cqh 10cqh");
  });
});
