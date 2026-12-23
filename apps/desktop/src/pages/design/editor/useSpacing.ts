import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { useMemo, useRef, useState } from "react";
import type { Box } from "../../../lib/editor/geometry";
import { measure, reflow, type Spacing } from "../../../lib/editor/reflow";
import { commitElements, shownElements, useElements } from "../../../store/elements";

export type SpacingKind = "gap" | "margin";

interface Session {
  kind: SpacingKind;
  /** The spread's elements when the slider was taken. */
  base: Element[];
  /** The ones being laid out. */
  layout: Element[];
  from: Spacing;
}

/** The elements a spacing change lays out: the selection, or the whole spread when none. */
function layoutOf(elements: readonly Element[], selection: readonly number[]): Element[] {
  const ids = new Set(selection);
  const chosen = ids.size > 0 ? elements.filter((e) => ids.has(e.id)) : elements;
  return chosen.filter((e) => !e.locked);
}

/**
 * The gap and margin sliders: the current values, and a live reflow while a slider moves that
 * saves as one undo step when it is let go.
 */
export function useSpacing(elements: readonly Element[], pages: readonly Box[]) {
  const selection = useElements((s) => s.selection);
  const session = useRef<Session | null>(null);
  const [moving, setMoving] = useState<{ kind: SpacingKind; value: number } | null>(null);
  const measured = useMemo(
    () => measure(layoutOf(elements, selection), pages),
    [elements, selection, pages],
  );

  const change = (kind: SpacingKind, value: number) => {
    if (!session.current || session.current.kind !== kind) {
      const base = shownElements();
      const layout = layoutOf(base, useElements.getState().selection);
      const from = measure(layout, pages);
      if (!from) return;
      session.current = { kind, base, layout, from };
    }
    const { base, layout, from } = session.current;
    const to = kind === "gap" ? { ...from, gap: value } : { ...from, margin: value };
    const byId = new Map(reflow(layout, pages, from, to).map((e) => [e.id, e]));
    useElements.getState().setPreview(base.map((e) => byId.get(e.id) ?? e));
    setMoving({ kind, value });
  };

  const end = () => {
    const s = session.current;
    session.current = null;
    setMoving(null);
    const preview = useElements.getState().preview;
    if (!s || !preview) return;
    void commitElements(preview, s.kind === "gap" ? "Changed the gap" : "Changed the margin");
  };

  const value = (kind: SpacingKind): number | null =>
    moving?.kind === kind ? moving.value : (measured?.[kind] ?? null);

  return { value, change, end, empty: measured === null };
}
