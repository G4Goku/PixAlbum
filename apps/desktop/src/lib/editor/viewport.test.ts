import { describe, expect, it } from "vitest";
import {
  ACTUAL_SIZE,
  FIT_PADDING,
  fitView,
  MAX_ZOOM,
  minZoom,
  panBy,
  toMm,
  toScreen,
  zoomAt,
  zoomPercent,
} from "./viewport";

const box = { w: 600, h: 300, bleed: 5 };

describe("viewport", () => {
  it("fits the spread with its bleed and centres the trim box", () => {
    const v = fitView({ w: 1264, h: 800 }, box);
    expect(v.zoom).toBeCloseTo((1264 - 2 * FIT_PADDING) / 610);
    const [l, t] = toScreen(v, -5, -5);
    const [r, b] = toScreen(v, 605, 305);
    expect(l).toBeCloseTo(FIT_PADDING);
    expect(r).toBeCloseTo(1264 - FIT_PADDING);
    expect((t + b) / 2).toBeCloseTo(400);
  });

  it("zooms about the pointer, within limits", () => {
    const v = { zoom: 2, x: 100, y: 50 };
    const before = toMm(v, 400, 300);
    const z = zoomAt(v, 4, 400, 300, 0.5);
    expect(toMm(z, 400, 300)[0]).toBeCloseTo(before[0]);
    expect(toMm(z, 400, 300)[1]).toBeCloseTo(before[1]);
    expect(zoomAt(v, 1e6, 0, 0, 0.5).zoom).toBe(MAX_ZOOM);
    expect(zoomAt(v, 0.01, 0, 0, 0.5).zoom).toBe(0.5);
  });

  it("pans, converts and reports the zoom as a percentage", () => {
    const v = panBy({ zoom: 2, x: 0, y: 0 }, 10, -4);
    expect(toScreen(v, 5, 5)).toEqual([20, 6]);
    expect(zoomPercent(ACTUAL_SIZE)).toBe(100);
    expect(zoomPercent(ACTUAL_SIZE * 2.5)).toBe(250);
    expect(minZoom({ zoom: 1, x: 0, y: 0 })).toBeCloseTo(ACTUAL_SIZE / 10);
    expect(minZoom({ zoom: 0.4, x: 0, y: 0 })).toBe(0.2);
  });
});
