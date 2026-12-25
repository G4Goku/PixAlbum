import { describe, expect, it } from "vitest";
import {
  adjustable,
  adjustOf,
  amountText,
  exposureText,
  NEUTRAL,
  percentText,
  withAdjust,
} from "./adjust";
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

  it("set a look and its amount, and take the look off", () => {
    const filled = frame(1, r(0, 0, 9, 9), { photo });
    const film = withAdjust({ look: "warm-film" })(filled);
    expect(adjustOf(film)).toEqual({ ...NEUTRAL, look: "warm-film" });
    const softer = withAdjust({ lookAmount: 40 })(film);
    expect(adjustOf(softer)).toMatchObject({ look: "warm-film", lookAmount: 40 });
    expect(withAdjust({ mono: true })(softer)).toMatchObject({
      adjust: { look: "warm-film", mono: true },
    });
    expect(withAdjust({ lookAmount: 0 })(film)).not.toHaveProperty("adjust");
    const off = withAdjust({ look: null })(withAdjust({ warmth: 10 })(film));
    expect(adjustOf(off)).toEqual({ ...NEUTRAL, warmth: 10 });
    expect(adjustOf(off)).not.toHaveProperty("look");
    expect(withAdjust({ look: null })(film)).not.toHaveProperty("adjust");
  });

  it("read as signed values", () => {
    expect(percentText(59.6)).toBe("60 %");
    expect(exposureText(0.5)).toBe("+0.5 EV");
    expect(exposureText(-1.25)).toBe("−1.25 EV");
    expect(exposureText(0)).toBe("0 EV");
    expect(amountText(20)).toBe("+20");
    expect(amountText(-35.4)).toBe("−35");
    expect(amountText(0)).toBe("0");
  });
});
