import { describe, expect, it } from "vitest";
import { formatShift, parseShift } from "./timeShift";

describe("formatShift", () => {
  it("writes signed clock shifts", () => {
    expect(formatShift(192)).toBe("+0:03:12");
    expect(formatShift(-8 * 3600)).toBe("-8:00:00");
    expect(formatShift(0)).toBe("+0:00:00");
    expect(formatShift(49 * 3600 + 5)).toBe("+2d 1:00:05");
  });
});

describe("parseShift", () => {
  it("reads what formatShift writes", () => {
    for (const s of [192, -8 * 3600, 0, 49 * 3600 + 5, -(3 * 86_400 + 59)]) {
      expect(parseShift(formatShift(s))).toBe(s);
    }
  });

  it("takes short forms", () => {
    expect(parseShift("-8:00")).toBe(-8 * 3600);
    expect(parseShift("0:03:12")).toBe(192);
    expect(parseShift(" + 1d ")).toBe(86_400);
    expect(parseShift("")).toBe(0);
    expect(parseShift("0")).toBe(0);
  });

  it("refuses what is not a shift", () => {
    for (const bad of ["abc", "1:60", "1:00:75", "+", "3", "1:2:3:4"]) {
      expect(parseShift(bad)).toBeNull();
    }
  });
});
