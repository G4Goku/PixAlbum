import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import { rectOf } from "./geometry";
import { measure, reflow } from "./reflow";
import { frame, r, shape } from "./testElements";

const page = { l: 0, t: 0, r: 100, b: 100 };
const book = [page, { l: 100, t: 0, r: 200, b: 100 }];
const rects = (els: Element[]) =>
  els.map((e) => {
    const q = rectOf(e);
    return [q.x, q.y, q.w, q.h].map((v) => Math.round(v * 1000) / 1000);
  });

describe("gap and margin", () => {
  // Two frames side by side above a wide one: margins 10, gaps 10.
  const layout = [
    frame(1, r(10, 10, 35, 35)),
    frame(2, r(55, 10, 35, 35)),
    frame(3, r(10, 55, 80, 35)),
  ];

  it("measures the gap and the margin", () => {
    expect(measure(layout, [page])).toEqual({ gap: 10, margin: 10 });
    expect(measure([frame(1, r(20, 30, 10, 10))], [page])).toEqual({ gap: null, margin: 20 });
  });

  it("moves shared edges about their midpoints for a new gap", () => {
    const out = reflow(layout, [page], { gap: 10, margin: 10 }, { gap: 4, margin: 10 });
    expect(rects(out)).toEqual([
      [10, 10, 38, 38],
      [52, 10, 38, 38],
      [10, 52, 80, 38],
    ]);
  });

  it("scales the layout into the new margin and keeps the gaps", () => {
    const out = reflow(layout, [page], { gap: 10, margin: 10 }, { gap: 10, margin: 20 });
    expect(rects(out)).toEqual([
      [20, 20, 25, 25],
      [55, 20, 25, 25],
      [20, 55, 60, 25],
    ]);
    expect(measure(out, [page])).toEqual({ gap: 10, margin: 20 });
  });

  it("lays out each page of a book on its own and leaves lines and turned elements", () => {
    const els = [
      frame(1, r(10, 10, 80, 80)),
      frame(2, r(110, 10, 80, 80)),
      shape(3, r(0, 50, 200, 0), "line"),
      frame(4, r(40, 40, 10, 10), { rotation: 10 }),
    ];
    expect(measure(els, book)).toEqual({ gap: null, margin: 10 });
    const out = reflow(els, book, { gap: null, margin: 10 }, { gap: null, margin: 5 });
    expect(rects(out)).toEqual([
      [5, 5, 90, 90],
      [105, 5, 90, 90],
      [0, 50, 200, 0],
      [40, 40, 10, 10],
    ]);
  });
});
