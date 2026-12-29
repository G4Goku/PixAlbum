import type {
  ClientFileView,
  CommentView_Serialize as CommentView,
  Element_Serialize as Element,
} from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import {
  fileLine,
  frameUnder,
  nextSpread,
  numbered,
  onSpread,
  openCounts,
  pinPoint,
} from "./comments";

const comment = (key: string, spread: number, at: string, extra: Partial<CommentView> = {}) =>
  ({
    key,
    round: 1,
    client: "Asha",
    spread,
    text: key,
    pin: null,
    at,
    done: false,
    changed: false,
    photo: null,
    ...extra,
  }) satisfies CommentView;

const list = [
  comment("b", 4, "2026-12-29T10:02:00Z"),
  comment("a", 4, "2026-12-29T10:01:00Z", { done: true }),
  comment("c", 7, "2026-12-29T10:03:00Z"),
  comment("old", 4, "2026-12-30T09:00:00Z", { round: 0 }),
  comment("gone", 0, "2026-12-29T10:04:00Z"),
];

describe("client comments", () => {
  it("are numbered on their spread by round, then time, and keep their numbers when done", () => {
    const n = numbered(list);
    const on4 = onSpread(n, 4);
    expect(on4.map((c) => [c.key, c.n])).toEqual([
      ["old", 1],
      ["b", 3],
      ["a", 2],
    ]);
  });

  it("count the open ones by spread, leaving out deleted spreads", () => {
    expect([...openCounts(list)]).toEqual([
      [4, 2],
      [7, 1],
    ]);
  });

  it("find the next spread with open comments, going round", () => {
    const counts = new Map([
      [4, 2],
      [7, 1],
    ]);
    const order = [110, 3, 4, 7, 9];
    expect(nextSpread(order, counts, 3)).toBe(4);
    expect(nextSpread(order, counts, 4)).toBe(7);
    expect(nextSpread(order, counts, 7)).toBe(4);
    expect(nextSpread(order, counts, null)).toBe(4);
    expect(nextSpread(order, new Map([[4, 1]]), 4)).toBeNull();
    expect(nextSpread(order, new Map(), 3)).toBeNull();
  });

  it("place pins on the trim and find the frame under one", () => {
    expect(pinPoint([0.5, 0.25], { x: 10, y: 20 }, { w: 200, h: 100 }, 2)).toEqual({
      left: 210,
      top: 70,
    });
    expect(pinPoint(null, { x: 0, y: 0 }, { w: 1, h: 1 }, 1)).toBeNull();
    const frame = (id: number, x: number, extra = {}) =>
      ({
        kind: "photo",
        id,
        rect: { x, y: 0, w: 100, h: 100 },
        ...extra,
      }) as unknown as Element;
    const elements = [frame(1, 0), frame(2, 50), frame(3, 50, { hidden: true })];
    const trim = { w: 200, h: 100 };
    expect(frameUnder(elements, [0.3, 0.5], trim)?.id).toBe(2);
    expect(frameUnder(elements, [0.1, 0.5], trim)?.id).toBe(1);
    expect(frameUnder(elements, [0.9, 0.5], trim)).toBeNull();
  });

  it("describe an imported file", () => {
    const file: ClientFileView = {
      round: 2,
      client: "Asha",
      savedAt: "2026-12-29T10:00:00Z",
      comments: 5,
      open: 1,
      albumApproved: false,
    };
    expect(fileLine(file, "en-GB")).toBe("Asha on proof 2, saved 29 Dec: 5 comments, 1 open");
    expect(fileLine({ ...file, comments: 0, savedAt: "?" }, "en-GB")).toBe(
      "Asha on proof 2: 0 comments",
    );
  });
});
