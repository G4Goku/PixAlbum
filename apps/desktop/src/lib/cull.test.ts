import type { PhotoColumns } from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import {
  actionLabel,
  BUCKETS,
  bestByScore,
  bucketById,
  buildCullCommands,
  NOT_CHECKED,
  reasonWords,
  tileReason,
} from "./cull";

function list(scores: number[]): PhotoColumns {
  const n = scores.length;
  return {
    ids: scores.map((_, i) => i + 1),
    aspect: Array(n).fill(1500),
    rating: Array(n).fill(0),
    flag: Array(n).fill(0),
    label: Array(n).fill(0),
    state: Array(n).fill(3),
    missing: [],
    score: scores,
    issues: Array(n).fill(0),
    group: Array(n).fill(0),
  };
}

describe("buckets", () => {
  it("have unique ids and filters in the shared language", () => {
    expect(new Set(BUCKETS.map((b) => b.id)).size).toBe(BUCKETS.length);
    for (const b of BUCKETS) {
      // Brackets balance, and action buckets hold unmarked photos only.
      expect(b.filter.split("(").length).toBe(b.filter.split(")").length);
      if (b.action) expect(b.filter.endsWith("and flag:none")).toBe(true);
    }
    expect(bucketById("soft").filter).toBe("issue:soft and flag:none");
    expect(bucketById("picks").filter).toBe("checked and not issue and not dup and flag:none");
    expect(bucketById("all").filter).toBe("");
  });
});

describe("bestByScore", () => {
  it("takes the highest scores, keeping list order on ties", () => {
    expect(bestByScore(list([50, 90, 70, 90]), 3)).toEqual([2, 4, 3]);
    expect(bestByScore(list([50, 90]), 10)).toEqual([2, 1]);
    expect(bestByScore(list([50, 90]), 0)).toEqual([]);
  });

  it("never picks a photo not checked yet", () => {
    expect(bestByScore(list([NOT_CHECKED, 40, NOT_CHECKED]), 3)).toEqual([2]);
  });
});

describe("words", () => {
  it("name issues for the panel and the tiles", () => {
    expect(reasonWords(1 | 2 | 16)).toEqual(["Soft focus", "Too dark", "Extra shot of a burst"]);
    expect(reasonWords(0)).toEqual([]);
    expect(tileReason(2 | 16)).toBe("Dark");
    expect(tileReason(16)).toBe("Extra");
    expect(tileReason(0)).toBeNull();
  });

  it("say what the buttons do", () => {
    expect(actionLabel("reject", 23)).toBe("Reject these 23");
    expect(actionLabel("reject", 1)).toBe("Reject this photo");
    expect(actionLabel("pick", 40)).toBe("Pick the best 40");
  });
});

describe("buildCullCommands", () => {
  it("opens the page on a bucket", () => {
    const opened: string[] = [];
    const commands = buildCullCommands((b) => opened.push(b));
    expect(commands.map((c) => c.label)).toContain("Cull: suggested rejects");
    for (const c of commands) c.run();
    expect(opened).toEqual(["rejects", "picks", "extras"]);
  });
});
