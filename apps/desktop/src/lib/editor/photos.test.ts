import type { Spread_Serialize as Spread } from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import {
  frameAt,
  frameFor,
  isPhotoFrame,
  nextTile,
  type PhotoElement,
  swapPhotos,
  usage,
  withPhoto,
} from "./photos";
import { frame, r, shape } from "./testElements";

const filled = (id: number, photo: number) =>
  withPhoto(frame(id, r(0, 0, 10, 10)) as PhotoElement, photo);

describe("photos in frames", () => {
  it("counts each photo's uses, frames and backgrounds", () => {
    const spreads = [
      {
        id: 1,
        background: { kind: "color", color: "#fff" },
        elements: [filled(1, 7), filled(2, 8)],
      },
      {
        id: 2,
        background: {
          kind: "image",
          photo: { id: 7, fp: "" },
          crop: { cx: 0.5, cy: 0.5, zoom: 1 },
          opacity: 1,
          color: "#fff",
        },
        elements: [filled(3, 7), frame(4, r(0, 0, 1, 1))],
      },
    ] as unknown as Spread[];
    const counts = usage(spreads);
    expect(counts.get(7)).toBe(3);
    expect(counts.get(8)).toBe(1);
    expect(counts.size).toBe(2);
  });

  it("fills a frame centred and swaps photos with their crops", () => {
    const a = { ...filled(1, 7), crop: { cx: 0.3, cy: 0.5, zoom: 2 } };
    const b = filled(2, 8);
    const [a2, b2] = swapPhotos(a, b);
    expect(a2.photo?.id).toBe(8);
    expect(b2.photo?.id).toBe(7);
    expect(b2.crop).toEqual({ cx: 0.3, cy: 0.5, zoom: 2 });
    expect(withPhoto(a, 9).crop).toEqual({ cx: 0.5, cy: 0.5, zoom: 1 });
  });

  it("finds the frame under a point, past shapes on top", () => {
    const elements = [frame(1, r(0, 0, 50, 50)), shape(2, r(0, 0, 50, 50), "rectangle")];
    expect(frameAt(elements, { x: 10, y: 10 }, 0)?.id).toBe(1);
    expect(frameAt(elements, { x: 60, y: 10 }, 0)).toBeNull();
    const locked = [frame(1, r(0, 0, 50, 50), { locked: true })];
    expect(frameAt(locked, { x: 10, y: 10 }, 0)).toBeNull();
  });

  it("makes a frame shaped like the photo, centred where it was dropped", () => {
    const pages = [
      { l: 0, t: 0, r: 200, b: 100 },
      { l: 200, t: 0, r: 400, b: 100 },
    ];
    const e = frameFor(7, 1.5, { x: 300, y: 50 }, pages);
    expect(isPhotoFrame(e) && e.photo?.id).toBe(7);
    expect(e.rect).toEqual({ x: 275, y: 50 - 50 / 3, w: 50, h: 100 / 3 });
    const tall = frameFor(7, 0.5, { x: 100, y: 50 }, pages);
    expect(tall.rect.w).toBe(25);
    expect(tall.rect.h).toBe(50);
  });
});

describe("nextTile", () => {
  it("moves by one across and by a row up and down", () => {
    expect(nextTile("ArrowRight", 2, 7, 2)).toBe(3);
    expect(nextTile("ArrowLeft", 2, 7, 2)).toBe(1);
    expect(nextTile("ArrowDown", 2, 7, 2)).toBe(4);
    expect(nextTile("ArrowUp", 2, 7, 2)).toBe(0);
  });

  it("stays put at the edges", () => {
    expect(nextTile("ArrowLeft", 0, 7, 2)).toBe(0);
    expect(nextTile("ArrowUp", 1, 7, 2)).toBe(1);
    expect(nextTile("ArrowRight", 6, 7, 2)).toBe(6);
    expect(nextTile("ArrowDown", 5, 7, 2)).toBe(5);
  });

  it("goes to the ends with Home and End", () => {
    expect(nextTile("Home", 4, 7, 2)).toBe(0);
    expect(nextTile("End", 1, 7, 2)).toBe(6);
  });

  it("ignores other keys", () => {
    expect(nextTile("Enter", 1, 7, 2)).toBeNull();
    expect(nextTile("a", 1, 7, 2)).toBeNull();
  });

  it("keeps a single tile", () => {
    for (const key of ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "End"]) {
      expect(nextTile(key, 0, 1, 2)).toBe(0);
    }
  });
});
