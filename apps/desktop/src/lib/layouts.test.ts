import type {
  LayoutItem_Serialize as LayoutItem,
  Preset_Serialize as Preset,
} from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import { frame, r, text } from "./editor/testElements";
import {
  cardColumns,
  cardOf,
  cardText,
  designText,
  frameCount,
  listKey,
  ownPageColor,
  pageOf,
  suggestionKey,
} from "./layouts";

const book = { page: { w: 300, h: 200 }, pagesPerSpread: 2, bleedMm: 3 } as Preset;

const item = (over: Partial<LayoutItem> = {}): LayoutItem => ({
  id: "p2-pair",
  saved: false,
  score: 92,
  reason: null,
  frames: [
    { rect: r(-3, -3, 303, 206), photo: 7, image: [0, -0.1, 1, 1.2], shown: null },
    { rect: r(330, 20, 240, 160), photo: null, image: [0, 0, 1, 1], shown: null },
  ],
  page: null,
  decor: [],
  ...over,
});

describe("suggestionKey", () => {
  it("follows the unlocked photo frames and their photos, not text or locked frames", () => {
    const filled = frame(2, r(0, 0, 10, 10), { photo: { id: 40, fp: "" } });
    const elements = [frame(1, r(0, 0, 10, 10)), text(3, r(0, 0, 5, 5)), filled];
    expect(suggestionKey(elements, 4)).toBe("1:-,2:40");
    const locked = frame(4, r(0, 0, 10, 10), { locked: true });
    expect(suggestionKey([...elements, locked], 4)).toBe("1:-,2:40");
    expect(suggestionKey([...elements].reverse(), 4)).toBe("2:40,1:-");
  });

  it("follows the count asked for when the spread has no photo frames", () => {
    expect(suggestionKey([text(3, r(0, 0, 5, 5))], 4)).toBe("blank:4");
    expect(suggestionKey([], 6)).toBe("blank:6");
  });
});

describe("listKey", () => {
  const photo = (id: number, photoId: number) =>
    frame(id, r(0, 0, 10, 10), { photo: { id: photoId, fp: "" } });

  it("is the suggestions' own key for that list", () => {
    expect(listKey("suggested", [], 6)).toBe("blank:6");
    expect(listKey("designs", [], 6)).not.toBe(listKey("suggested", [], 6));
  });

  it("asks again when the look is switched off", () => {
    expect(listKey("designs", [], 4, false)).not.toBe(listKey("designs", [], 4, true));
  });

  it("follows only the photos for designs, so trying one keeps the list", () => {
    const before = [photo(1, 40), photo(2, 7)];
    const after = [photo(9, 7), frame(10, r(0, 0, 10, 10)), photo(11, 40)];
    expect(listKey("designs", after, 4)).toBe(listKey("designs", before, 4));
    expect(listKey("designs", [photo(1, 40)], 4)).not.toBe(listKey("designs", before, 4));
    expect(listKey("designs", [], 6)).toBe(listKey("designs", [], 4));
  });
});

describe("designText", () => {
  it("says how many photos a design holds, and how many frames stay empty", () => {
    const [filled, empty] = item().frames as [LayoutItem["frames"][0], LayoutItem["frames"][0]];
    expect(designText(item())).toBe("1 of 2 empty");
    expect(designText(item({ frames: [filled, filled] }))).toBe("2 photos");
    expect(designText(item({ frames: [empty, empty, empty] }))).toBe("3 photos");
    expect(designText(item({ frames: [filled] }))).toBe("1 photo");
  });
});

describe("pageOf", () => {
  const items = Array.from({ length: 20 }, (_, i) => i);

  it("shows eight at a time and wraps round", () => {
    expect(pageOf(items, 0)).toEqual([0, 1, 2, 3, 4, 5, 6, 7]);
    expect(pageOf(items, 2)).toEqual([16, 17, 18, 19]);
    expect(pageOf(items, 3)).toEqual(pageOf(items, 0));
    expect(pageOf(items, -1)).toEqual(pageOf(items, 2));
  });

  it("shows everything when there are eight or fewer", () => {
    expect(pageOf([1, 2, 3], 5)).toEqual([1, 2, 3]);
  });
});

describe("cardOf", () => {
  it("places frames and photos as percentages of the trimmed spread", () => {
    const card = cardOf(item(), book);
    expect(card.aspect).toBe(3);
    expect(card.fold).toBe(50);
    expect(card.frames[0]?.box).toEqual({ left: -0.5, top: -1.5, width: 50.5, height: 103 });
    expect(card.frames[0]?.image).toEqual({ left: 0, top: -10, width: 100, height: 120 });
    expect(card.frames[1]?.photo).toBeNull();
  });

  it("has no fold on a single page", () => {
    expect(cardOf(item(), { ...book, pagesPerSpread: 1 }).fold).toBeNull();
  });

  it("gives wide spreads a column of their own", () => {
    expect(cardColumns(book)).toBe(1);
    expect(cardColumns({ ...book, page: { w: 200, h: 200 } })).toBe(2);
  });
});

describe("card words", () => {
  it("names what costs most, or that the layout fits", () => {
    expect(cardText(item())).toBe("Fits well");
    expect(cardText(item({ reason: "crops 14 % of the photos" }))).toBe("Crops 14 % of the photos");
  });

  it("counts photos and empty frames", () => {
    const empty = frame(1, r(0, 0, 10, 10));
    const full = frame(2, r(0, 0, 10, 10), { photo: { id: 9, fp: "" } });
    expect(frameCount([full])).toBe("1 photo");
    expect(frameCount([full, full])).toBe("2 photos");
    expect(frameCount([empty, empty, empty])).toBe("3 empty frames");
    expect(frameCount([empty, full, full])).toBe("3 frames, 2 with photos");
  });
});

describe("a design's card", () => {
  const words = { ...text(0, r(60, 80, 120, 10)), text: "Names", sizePt: 72 / 2.54, rotation: -90 };
  const design = item({
    page: { kind: "color", color: "#EFE3D8" },
    frames: [
      {
        rect: r(0, 0, 300, 200),
        photo: 7,
        image: [0, 0, 1, 1],
        shown: {
          opacity: 0.3,
          mono: true,
          edgeMm: 2,
          radiusMm: 4,
          cornersMm: null,
          mask: { shape: "circle", fade: { edge: "bottom", size: 0.4 } },
        },
      },
    ],
    decor: [{ over: 1, element: words }],
  });

  it("shows the photo's look in shares of the card's height", () => {
    const card = cardOf(design, book);
    expect(card.page).toBe("#EFE3D8");
    expect(card.frames[0]?.shown).toEqual({
      opacity: 0.3,
      mono: true,
      edge: 1,
      radius: "2cqh",
      mask: "linear-gradient(to top, transparent, black 40%)",
      clip: "circle(closest-side)",
    });
  });

  it("has the spread's own page colour when the design sets none", () => {
    const white = { kind: "color" as const, color: "#FFFFFF" };
    const dark = { kind: "color" as const, color: "#331111" };
    const mark = { placed: [], mono: [], edged: [], page: { before: white, set: dark } };
    expect(ownPageColor({ background: dark, design: mark })).toBe("#FFFFFF");
    // Recoloured since: the user's own colour.
    expect(ownPageColor({ background: { ...dark, color: "#444444" }, design: mark })).toBe(
      "#444444",
    );
    expect(cardOf(item(), book, "#FFFFFF").page).toBe("#FFFFFF");
    expect(cardOf(design, book, "#FFFFFF").page).toBe("#EFE3D8");
  });

  it("places the words, turned and sized", () => {
    const [d] = cardOf(design, book).decor;
    expect(d?.over).toBe(1);
    expect(d?.box).toEqual({ left: 10, top: 40, width: 20, height: 5 });
    expect(d?.words).toMatchObject({ text: "Names", turn: -90 });
    expect(d?.words?.size).toBeCloseTo(5, 5);
  });
});
