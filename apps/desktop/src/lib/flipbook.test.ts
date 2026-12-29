import { describe, expect, it } from "vitest";
import {
  changesLine,
  clampPin,
  commentsFile,
  emptyState,
  type FlipbookData,
  type FlipbookPage,
  fileName,
  pageKey,
  pinFromPoint,
  readSaved,
  sendWords,
  sinceLabel,
  tally,
} from "../../../../assets/proof/flipbook.js";

const data: FlipbookData = {
  proof: "p1",
  album: "a1",
  albumName: "Asha & Rahul",
  studio: "Lumen",
  round: 2,
  atMs: 0,
  commentsVersion: 1,
  pages: [
    { spread: null, label: "Cover", file: "spreads/cover.jpg", width: 1600, height: 600 },
    { spread: 7, label: "Spread 1", file: "spreads/01.jpg", width: 1600, height: 800 },
    { spread: 9, label: "Spread 2", file: "spreads/02.jpg", width: 1600, height: 800 },
  ],
};

describe("flipbook", () => {
  it("keys pages by spread id, the cover as cover", () => {
    expect(data.pages.map(pageKey)).toEqual(["cover", "7", "9"]);
  });

  it("keeps pins on the spread", () => {
    expect(clampPin(-0.2, 1.7)).toEqual([0, 1]);
    expect(clampPin(Number.NaN, 0.123456)).toEqual([0, 0.1235]);
    const rect = { left: 100, top: 50, width: 800, height: 400 };
    expect(pinFromPoint(rect, 500, 150)).toEqual([0.5, 0.25]);
  });

  it("reads back what the browser kept for this proof only", () => {
    const kept = {
      proof: "p1",
      client: "Asha",
      album: "approved",
      albumAt: "t",
      pages: {
        "7": {
          verdict: "changes",
          comments: [
            { id: "c1", text: "Brighter", pin: [0.2, 3], at: "t1" },
            { id: "c2", text: "   ", pin: null, at: "t2" },
          ],
        },
        "99": { verdict: "approved", comments: [] },
        cover: { verdict: "maybe", comments: "x" },
      },
    };
    const state = readSaved(JSON.stringify(kept), data);
    expect(state.client).toBe("Asha");
    expect(state.album).toBe("approved");
    expect(Object.keys(state.pages).sort()).toEqual(["7", "cover"]);
    expect(state.pages["7"]).toEqual({
      verdict: "changes",
      comments: [{ id: "c1", text: "Brighter", pin: [0.2, 1], at: "t1" }],
    });
    expect(state.pages.cover).toEqual({ verdict: null, comments: [] });
    expect(readSaved(JSON.stringify({ ...kept, proof: "other" }), data)).toEqual(emptyState());
    expect(readSaved("{not json", data)).toEqual(emptyState());
  });

  it("writes the comments file for every page", () => {
    const state = emptyState();
    state.client = " Asha ";
    state.pages["9"] = {
      verdict: "approved",
      comments: [{ id: "c1", text: "Love it", pin: null, at: "t" }],
    };
    const file = commentsFile(data, state, "now");
    expect(file).toMatchObject({
      pixalbumComments: 1,
      proof: "p1",
      album: "a1",
      round: 2,
      client: "Asha",
      savedAt: "now",
      albumVerdict: null,
    });
    expect(file.spreads.map((s) => [s.spread, s.verdict, s.comments.length])).toEqual([
      [null, null, 0],
      [7, null, 0],
      [9, "approved", 1],
    ]);
    expect(tally(data, state)).toEqual({ pages: 3, approved: 1, changes: 0, comments: 1 });
  });

  it("names the file safely", () => {
    expect(fileName("Asha & Rahul", 2)).toBe("Asha & Rahul comments 2.json");
    expect(fileName('A/B: "C"?. ', 1)).toBe("A_B_ _C__ comments 1.json");
    expect(fileName("  ", 3)).toBe("Album comments 3.json");
  });

  it("marks what changed since the previous proof", () => {
    const [cover, first, second] = data.pages as [FlipbookPage, FlipbookPage, FlipbookPage];
    const changed: FlipbookPage = { ...first, since: "changed" };
    const added: FlipbookPage = { ...second, since: "new" };
    expect(changesLine(data)).toBe("");
    // No earlier proof: nothing to mark.
    expect(sinceLabel(data, changed)).toBe("");
    const next: FlipbookData = { ...data, previous: 1, pages: [cover, changed, added] };
    expect(sinceLabel(next, cover)).toBe("");
    expect(sinceLabel(next, changed)).toBe("Changed since proof 1");
    expect(sinceLabel(next, added)).toBe("New since proof 1");
    expect(changesLine(next)).toBe(" 1 page changed and 1 is new since proof 1.");
    expect(changesLine({ ...next, pages: [changed, changed] })).toBe(
      " 2 pages changed since proof 1.",
    );
  });

  it("saves a file offline and sends on the studio's network", () => {
    const offline = sendWords(data);
    expect(offline.button).toBe("Save comments");
    expect(offline.hint).toContain("send the file to Lumen");
    const shared = sendWords({ ...data, share: true });
    expect(shared.button).toBe("Send to the studio");
    expect(shared.hint).toBe("Comment on any spread, then send your comments to Lumen.");
    expect(shared.unsaved).toBe("Changes not sent yet.");
    expect(sendWords({ studio: null, share: true }).hint).toContain("to the studio.");
  });
});
