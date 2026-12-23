import { describe, expect, it } from "vitest";
import {
  clickSelect,
  EMPTY_SELECTION,
  jumpTo,
  keepListed,
  keepListedFollowing,
  moveFocus,
  type Selection,
  selectAll,
  selectedInOrder,
} from "./selection";

const order = [10, 11, 12, 13, 14, 15];
const plain = { range: false, toggle: false };
const ids = (s: Selection) => [...s.ids].sort((a, b) => a - b);

describe("clickSelect", () => {
  it("selects one photo, toggles with Ctrl and selects ranges with Shift", () => {
    let s = clickSelect(EMPTY_SELECTION, order, 11, plain);
    expect(ids(s)).toEqual([11]);
    s = clickSelect(s, order, 14, { range: true, toggle: false });
    expect(ids(s)).toEqual([11, 12, 13, 14]);
    expect(s.anchor).toBe(11);
    expect(s.focus).toBe(14);
    // Shift again from the same anchor replaces the range.
    s = clickSelect(s, order, 10, { range: true, toggle: false });
    expect(ids(s)).toEqual([10, 11]);
    s = clickSelect(s, order, 15, { range: false, toggle: true });
    expect(ids(s)).toEqual([10, 11, 15]);
    s = clickSelect(s, order, 10, { range: false, toggle: true });
    expect(ids(s)).toEqual([11, 15]);
    // Ctrl+Shift adds a range to what is selected.
    s = clickSelect(s, order, 13, { range: true, toggle: true });
    expect(ids(s)).toEqual([10, 11, 12, 13, 15]);
  });
});

describe("moveFocus", () => {
  it("moves and clamps, selecting only the new photo", () => {
    let s = moveFocus(EMPTY_SELECTION, order, 1, false);
    expect(s.focus).toBe(10);
    s = moveFocus(s, order, 3, false);
    expect(s.focus).toBe(13);
    expect(ids(s)).toEqual([13]);
    s = moveFocus(s, order, 10, false);
    expect(s.focus).toBe(15);
    s = moveFocus(EMPTY_SELECTION, order, -1, false);
    expect(s.focus).toBe(15);
  });

  it("extends from the anchor with Shift", () => {
    let s = clickSelect(EMPTY_SELECTION, order, 12, plain);
    s = moveFocus(s, order, 2, true);
    expect(ids(s)).toEqual([12, 13, 14]);
    s = moveFocus(s, order, -3, true);
    expect(ids(s)).toEqual([11, 12]);
    expect(moveFocus(s, [], 1, false)).toEqual(EMPTY_SELECTION);
  });

  it("jumps to a photo", () => {
    const s = jumpTo(clickSelect(EMPTY_SELECTION, order, 14, plain), order, 11, true);
    expect(ids(s)).toEqual([11, 12, 13, 14]);
    expect(ids(jumpTo(s, order, 15, false))).toEqual([15]);
  });
});

describe("list changes", () => {
  it("keeps only listed photos and returns the same object when nothing changed", () => {
    const s = selectAll(order);
    expect(s.focus).toBe(10);
    expect(keepListed(s, new Set(order))).toBe(s);
    const kept = keepListed(s, new Set([11, 12]));
    expect(ids(kept)).toEqual([11, 12]);
    expect(kept.focus).toBeNull();
    expect(kept.anchor).toBeNull();
  });

  it("orders the selection like the list", () => {
    const s = clickSelect(clickSelect(EMPTY_SELECTION, order, 14, plain), order, 11, {
      range: false,
      toggle: true,
    });
    expect(selectedInOrder(s, order)).toEqual([11, 14]);
  });
});

describe("keepListedFollowing", () => {
  it("moves the keyboard on when the focused photo leaves the list", () => {
    const one = clickSelect(EMPTY_SELECTION, order, 12, { range: false, toggle: false });
    const next = keepListedFollowing(one, order, new Set([10, 11, 13, 14]));
    expect(next.focus).toBe(13);
    expect(ids(next)).toEqual([13]);
    const last = clickSelect(EMPTY_SELECTION, order, 15, { range: false, toggle: false });
    expect(keepListedFollowing(last, order, new Set([10, 11])).focus).toBe(11);
    expect(keepListedFollowing(last, order, new Set()).focus).toBeNull();
    // Still listed: nothing moves.
    expect(keepListedFollowing(one, order, new Set(order))).toBe(one);
  });
});
