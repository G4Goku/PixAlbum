import type { ProofRoundView } from "@pixalbum/bindings";
import { describe, expect, it } from "vitest";
import { nextRound, roundLine } from "./proofs";

const round = (n: number, pages: number): ProofRoundView => ({
  n,
  atMs: Date.UTC(2026, 11, 29, 12),
  folder: `D:/x/Album proof ${n}`,
  zip: `D:/x/Album proof ${n}.zip`,
  pages,
  there: true,
});

describe("proof rounds", () => {
  it("say which proof, when and how big", () => {
    expect(roundLine(round(2, 31), "en-GB")).toBe("Proof 2, made 29 Dec 2026, 31 pages");
    expect(roundLine(round(1, 1), "en-GB")).toBe("Proof 1, made 29 Dec 2026, 1 page");
  });

  it("count on from the highest round", () => {
    expect(nextRound(null)).toBe(1);
    expect(nextRound([round(3, 1), round(1, 1)])).toBe(4);
  });
});
