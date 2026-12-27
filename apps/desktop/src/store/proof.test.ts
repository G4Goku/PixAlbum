import { commands } from "@pixalbum/bindings";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { type ProofAsk, sameAsk, useProof } from "./proof";

const album = {};
const ask = (over: Partial<ProofAsk> = {}): ProofAsk => ({
  spread: 1,
  width: 2048,
  marks: true,
  paper: false,
  album,
  ...over,
});
const view = (token: number) => ({
  token,
  width: 2048,
  height: 1024,
  outOfGamut: 0.25,
  profile: "Lab paper",
  builtin: false,
});

describe("proof store", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    useProof.setState({ on: false, shown: null, error: null });
  });
  afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
  });

  it("tells asks apart by everything that changes the picture", () => {
    expect(sameAsk(ask(), ask())).toBe(true);
    expect(sameAsk(ask(), ask({ width: 2304 }))).toBe(false);
    expect(sameAsk(ask(), ask({ paper: true }))).toBe(false);
    expect(sameAsk(ask(), ask({ album: {} }))).toBe(false);
  });

  it("asks once things settle and keeps only the latest reply", async () => {
    const replies: ((v: ReturnType<typeof view>) => void)[] = [];
    const call = vi
      .spyOn(commands, "spreadProof")
      .mockImplementation(() => new Promise((resolve) => replies.push(resolve)));
    useProof.getState().ask(ask());
    expect(call).not.toHaveBeenCalled();
    useProof.getState().toggle();
    useProof.getState().ask(ask({ spread: 1 }));
    useProof.getState().ask(ask({ spread: 2 }));
    vi.advanceTimersByTime(300);
    expect(call).toHaveBeenCalledTimes(1);
    expect(call).toHaveBeenLastCalledWith(2, 2048, false, true);
    useProof.getState().ask(ask({ spread: 3 }));
    vi.advanceTimersByTime(300);
    replies[0]?.(view(1));
    replies[1]?.(view(2));
    await vi.waitFor(() => expect(useProof.getState().shown?.spread).toBe(3));
    expect(useProof.getState().shown?.url).toMatch(/\/proof\/2$/);
    expect(useProof.getState().shown?.outOfGamut).toBe(0.25);
    useProof.getState().toggle();
    expect(useProof.getState().shown).toBeNull();
  });
});
