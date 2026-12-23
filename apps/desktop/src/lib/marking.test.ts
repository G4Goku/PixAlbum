import { describe, expect, it } from "vitest";
import { markForKey, markTargets, resolveToggle } from "./marking";
import { clickSelect, EMPTY_SELECTION } from "./selection";

const key = (key: string, code: string, shiftKey = false) => ({ key, code, shiftKey });

describe("markForKey", () => {
  it("maps digits by position and letters by key", () => {
    expect(markForKey(key("3", "Digit3"))).toEqual({ set: { rating: 3 }, advance: false });
    expect(markForKey(key("0", "Numpad0"))?.set).toEqual({ rating: 0 });
    // AZERTY: the 4 key types an apostrophe.
    expect(markForKey(key("'", "Digit4"))?.set).toEqual({ rating: 4 });
    expect(markForKey(key("$", "Digit4", true))).toEqual({ set: { rating: 4 }, advance: true });
    // Input with no key position (remote desktop, macro tools) still works by character.
    expect(markForKey(key("4", ""))?.set).toEqual({ rating: 4 });
    expect(markForKey(key("8", "Unidentified"))?.set).toEqual({ label: "green" });
    expect(markForKey(key("7", "Digit7"))).toEqual({
      set: { label: "yellow" },
      advance: false,
      toggles: "yellow",
    });
    expect(markForKey(key("P", "KeyP", true))).toEqual({ set: { flag: 1 }, advance: true });
    expect(markForKey(key("x", "KeyX"))?.set).toEqual({ flag: -1 });
    expect(markForKey(key("u", "KeyU"))?.set).toEqual({ flag: 0 });
    expect(markForKey(key("q", "KeyQ"))).toBeNull();
  });
});

describe("markTargets", () => {
  const order = [1, 2, 3, 4];
  const plain = { range: false, toggle: false };

  it("uses the selection in the grid and the focused photo elsewhere", () => {
    let sel = clickSelect(EMPTY_SELECTION, order, 2, plain);
    sel = clickSelect(sel, order, 4, { range: true, toggle: false });
    expect(markTargets("grid", sel, order)).toEqual([2, 3, 4]);
    expect(markTargets("loupe", sel, order)).toEqual([4]);
    expect(markTargets("compare", sel, order)).toEqual([4]);
    const focusOnly = { ids: new Set<number>(), focus: 3, anchor: 3 };
    expect(markTargets("grid", focusOnly, order)).toEqual([3]);
    expect(markTargets("grid", EMPTY_SELECTION, order)).toEqual([]);
  });
});

describe("resolveToggle", () => {
  const labels: Record<number, number> = { 1: 1, 2: 1, 3: 3 };
  const labelOf = (id: number) => labels[id] ?? 0;
  const red = markForKey(key("6", "Digit6"));

  it("clears a label every target already has", () => {
    if (!red) throw new Error("6 is red");
    expect(resolveToggle(red, [1, 2], labelOf)).toEqual({ label: "none" });
    expect(resolveToggle(red, [1, 3], labelOf)).toEqual({ label: "red" });
    expect(resolveToggle(red, [], labelOf)).toEqual({ label: "red" });
    const pick = { set: { flag: 1 }, advance: false };
    expect(resolveToggle(pick, [1], labelOf)).toEqual({ flag: 1 });
  });
});
