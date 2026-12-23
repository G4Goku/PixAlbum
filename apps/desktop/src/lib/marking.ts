import type { MarkSet_Deserialize as MarkSet } from "@pixalbum/bindings";
import { LABELS, type Label } from "./filter";
import { type Selection, selectedInOrder } from "./selection";

export type { MarkSet };

/** A mark asked for from the keyboard. */
export interface KeyMark {
  set: MarkSet;
  /** Shift was held: move to the next photo afterwards, for culling at speed. */
  advance: boolean;
  /** A label key: on photos that all have this label already, it takes the label off. */
  toggles?: Label;
}

const LABEL_KEYS: Record<string, Label> = { "6": "red", "7": "yellow", "8": "green", "9": "blue" };

/**
 * The mark a key gives: 0–5 stars, 6–9 red/yellow/green/blue, P pick, X reject, U unflag.
 * Digits are read by key position, so they work on any keyboard layout and with Shift held; input
 * that reports no position (remote desktop, macro tools) falls back to the character.
 */
export function markForKey(e: { key: string; code: string; shiftKey: boolean }): KeyMark | null {
  const advance = e.shiftKey;
  const digit =
    /^(?:Digit|Numpad)(\d)$/.exec(e.code)?.[1] ?? (/^\d$/.test(e.key) ? e.key : undefined);
  if (digit !== undefined) {
    const n = Number(digit);
    if (n <= 5) return { set: { rating: n }, advance };
    const label = LABEL_KEYS[digit];
    return label ? { set: { label }, advance, toggles: label } : null;
  }
  switch (e.key.toLowerCase()) {
    case "p":
      return { set: { flag: 1 }, advance };
    case "x":
      return { set: { flag: -1 }, advance };
    case "u":
      return { set: { flag: 0 }, advance };
    default:
      return null;
  }
}

/**
 * The photos a mark applies to. In the grid: the selection, or the focused photo when nothing is
 * selected. In the loupe and compare: only the photo the keyboard is on.
 */
export function markTargets(
  view: "grid" | "loupe" | "compare",
  sel: Selection,
  order: readonly number[],
): number[] {
  if (view === "grid") {
    const picked = selectedInOrder(sel, order);
    if (picked.length > 0) return picked;
  }
  return sel.focus === null ? [] : [sel.focus];
}

/** `mark.set`, or "clear the label" when every target already has the label the key gives. */
export function resolveToggle(
  mark: KeyMark,
  targets: readonly number[],
  labelOf: (id: number) => number,
): MarkSet {
  if (!mark.toggles || targets.length === 0) return mark.set;
  const code = LABELS.indexOf(mark.toggles) + 1;
  return targets.every((id) => labelOf(id) === code) ? { label: "none" } : mark.set;
}
