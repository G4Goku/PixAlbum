import { describe, expect, it } from "vitest";
import { adjustable, adjustOf, amountText, exposureText, NEUTRAL, withAdjust } from "./adjust";
import { frame, r, shape } from "./testElements";

const photo = { id: 4, fp: "abc" };

describe("photo adjustments", () => {
  it("apply to photo frames with a photo only", () => {
    const filled = frame(1, r(0, 0, 9, 9), { photo });
    expect(adjustable(filled)).toBe(true);
    expect(adjustable(frame(2, r(0, 0, 9, 9)))).toBe(false);
    const box = shape(3, r(0, 0, 9, 9), "rectangle");
    expect(withAdjust({ warmth: 20 })(box)).toBe(box);
  });

  it("merge a change into the frame's values and drop neutral ones", () => {
    const filled = frame(1, r(0, 0, 9, 9), { photo });
    expect(adjustOf(filled)).toEqual(NEUTRAL);
    const warm = withAdjust({ warmth: 20 })(filled);
    expect(adjustOf(warm)).toEqual({ ...NEUTRAL, warmth: 20 });
    const both = withAdjust({ mono: true })(warm);
    expect(adjustOf(both)).toEqual({ ...NEUTRAL, warmth: 20, mono: true });
    expect(withAdjust({ warmth: 0, mono: false })(both)).not.toHaveProperty("adjust");
    expect(withAdjust(null)(both)).not.toHaveProperty("adjust");
  });

  it("read as signed values", () => {
    expect(exposureText(0.5)).toBe("+0.5 EV");
    expect(exposureText(-1.25)).toBe("−1.25 EV");
    expect(exposureText(0)).toBe("0 EV");
    expect(amountText(20)).toBe("+20");
    expect(amountText(-35.4)).toBe("−35");
    expect(amountText(0)).toBe("0");
  });
});
