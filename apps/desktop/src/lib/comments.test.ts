import type {
  ClientFileView,
  CommentView_Serialize as CommentView,
  Element_Serialize as Element,
  PageStatusView,
  SpreadState,
} from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import {
  fileLine,
  frameUnder,
  nextSpread,
  notApprovedLine,
  numbered,
  onSpread,
  openCounts,
  pinPoint,
  ranges,
  stateLine,
  stripMark,
} from "./comments";

const page = (spread: number, state: SpreadState, proofed = 1, round = 1): PageStatusView => ({
  spread,
  state,
  round,
  client: "Asha",
  proofed,
});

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

describe("client answers", () => {
  it("says where the client stands on a spread", () => {
    expect(stateLine(page(1, "approved"))).toBe("Asha approved this spread on proof 1.");
    expect(stateLine(page(1, "changes"))).toBe("Asha asked for changes on proof 1.");
    expect(stateLine(page(1, "approved"), true)).toBe("Asha approved the cover on proof 1.");
    expect(stateLine(page(1, "changed", 2))).toBe("Changed since proof 2.");
    expect(stateLine(page(1, "waiting", 2, 0))).toBe("Waiting for the client's answer to proof 2.");
    expect(stateLine(page(1, "new", 0, 0))).toBe("Not in a proof yet.");
    expect(stateLine(undefined)).toBe("Not in a proof yet.");
  });

  it("marks approved, asked and changed spreads on the strip only", () => {
    expect(stripMark("approved")?.kind).toBe("approved");
    expect(stripMark("changes")?.kind).toBe("changes");
    expect(stripMark("changed")?.kind).toBe("changed");
    expect(stripMark("waiting")).toBeNull();
    expect(stripMark("new")).toBeNull();
    expect(stripMark(undefined)).toBeNull();
  });

  it("joins runs of numbers", () => {
    expect(ranges([8, 3, 5, 4])).toBe("3–5, 8");
    expect(ranges([2])).toBe("2");
    expect(ranges([])).toBe("");
  });

  it("lists the pages not approved, by reason", () => {
    const number = (id: number) => (id === 100 ? 0 : id);
    expect(notApprovedLine([page(1, "new", 0, 0)], number)).toBe("");
    expect(notApprovedLine([page(1, "approved"), page(2, "approved")], number)).toBe("");
    const pages = [
      page(100, "changed"),
      page(1, "approved"),
      page(3, "changes"),
      page(4, "changed"),
      page(6, "waiting", 1, 0),
      page(7, "waiting", 1, 0),
      page(9, "new", 0, 0),
    ];
    expect(notApprovedLine(pages, number)).toBe(
      "Not approved by the client: spread 3 (needs changes); the cover and spread 4 (changed since the proof); spreads 6–7 (no answer yet); spread 9 (not in a proof yet).",
    );
  });
});
