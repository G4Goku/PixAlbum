import { describe, expect, it } from "vitest";
import { describeFrames, frameStats } from "./scrollBench";

describe("frameStats", () => {
  it("sums up steady 60 Hz frames", () => {
    const s = frameStats(Array.from({ length: 120 }, () => 16.7));
    expect(s).toEqual({ frames: 120, fps: 60, p50: 17, p95: 17, max: 17, late: 0 });
  });

  it("counts frames that missed a refresh", () => {
    const intervals = [...Array.from({ length: 18 }, () => 8.3), 40, 30];
    const s = frameStats(intervals);
    expect(s.frames).toBe(20);
    expect(s.p50).toBe(8);
    expect(s.p95).toBe(30);
    expect(s.max).toBe(40);
    expect(s.late).toBe(2);
  });

  it("copes with no frames", () => {
    expect(frameStats([])).toEqual({ frames: 0, fps: 0, p50: 0, p95: 0, max: 0, late: 0 });
    expect(describeFrames(frameStats([]))).toBe("Grid scrolling: nothing to scroll.");
  });

  it("says it in one line", () => {
    expect(describeFrames(frameStats([16, 17, 18, 50]))).toBe(
      "Grid scrolling: 40 fps on average; 95% of frames within 50 ms, slowest 50 ms; 1 of 4 frames late.",
    );
  });
});
