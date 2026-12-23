import { describe, expect, it } from "vitest";
import { clampCrop, fitCrop, fitZoom, panCrop, placement, zoomCrop } from "./crop";

// A 3:2 photo in a 100 × 100 mm frame: filled, it is 150 × 100 mm.
const A = 1.5;

describe("crop", () => {
  it("fits the whole photo", () => {
    expect(fitZoom(A, 100, 100)).toBeCloseTo(2 / 3);
    expect(fitZoom(A, 150, 100)).toBeCloseTo(1, 6);
    const p = placement(A, 100, 100, fitCrop(A, 100, 100));
    expect(p.w).toBeCloseTo(100);
    expect(p.h).toBeCloseTo(66.667, 2);
  });

  it("pans by the distance dragged, up to the photo's edge", () => {
    const start = { cx: 0.5, cy: 0.5, zoom: 1 };
    const moved = panCrop(start, A, 100, 100, 15, 0);
    // The photo moved 15 mm right, so the frame shows 15 mm further left of it.
    expect(moved.cx).toBeCloseTo(0.5 - 15 / 150);
    expect(moved.cy).toBe(0.5);
    // The photo is only 50 mm wider than the frame: it moves 25 mm at most each way.
    expect(panCrop(start, A, 100, 100, 80, 0).cx).toBeCloseTo(50 / 150);
    expect(panCrop(start, A, 100, 100, -80, 0).cx).toBeCloseTo(100 / 150);
    // Down there is nothing to show past the edges.
    expect(panCrop(start, A, 100, 100, 0, 30).cy).toBe(0.5);
  });

  it("zooms about the same centre, not below fit", () => {
    const start = { cx: 0.4, cy: 0.5, zoom: 1 };
    const zoomed = zoomCrop(start, A, 100, 100, 2);
    expect(zoomed.zoom).toBe(2);
    expect(zoomed.cx).toBeCloseTo(0.4);
    expect(zoomCrop(start, A, 100, 100, 0.1).zoom).toBeCloseTo(2 / 3);
  });

  it("keeps the centre where the frame stays on the photo", () => {
    expect(clampCrop({ cx: 0, cy: 1, zoom: 1 }, A, 100, 100)).toEqual({
      cx: 1 / 3,
      cy: 0.5,
      zoom: 1,
    });
    expect(clampCrop({ cx: 0.2, cy: 0.2, zoom: 50 }, A, 100, 100).zoom).toBe(20);
  });
});
