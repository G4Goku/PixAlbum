import { describe, expect, it } from "vitest";
import { rulerTicks } from "./rulers";

describe("rulerTicks", () => {
  it("labels whole inches when an inch is wide enough", () => {
    const ticks = rulerTicks("in", 3, 0, 304.8);
    const majors = ticks.filter((t) => t.major);
    expect(majors[0]).toEqual({ mm: 0, major: true, label: "0" });
    expect(majors.map((t) => t.label)).toContain("12");
    expect(majors.every((t) => Math.abs(t.mm / 25.4 - Math.round(t.mm / 25.4)) < 1e-9)).toBe(true);
    expect(ticks.some((t) => !t.major)).toBe(true);
  });

  it("spreads labels out when zoomed out and drops minor ticks that would crowd", () => {
    const far = rulerTicks("mm", 0.2, 0, 1200).filter((t) => t.major);
    const step = (far[1]?.mm ?? 0) - (far[0]?.mm ?? 0);
    expect(step * 0.2).toBeGreaterThanOrEqual(64);
    const crowded = rulerTicks("mm", 0.6, 0, 600);
    const gaps = crowded.slice(1).map((t, i) => (t.mm - (crowded[i]?.mm ?? 0)) * 0.6);
    expect(Math.min(...gaps)).toBeGreaterThanOrEqual(7);
  });

  it("starts at the first tick inside the range, including negative (bleed) positions", () => {
    const ticks = rulerTicks("cm", 4, -5, 30);
    expect(ticks[0]?.mm).toBeGreaterThanOrEqual(-5);
    expect(ticks.find((t) => t.mm === 0)?.label).toBe("0");
    expect(ticks.find((t) => Math.abs(t.mm - 20) < 1e-9)?.label).toBe("2");
  });
});
