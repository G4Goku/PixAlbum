import { type PointerEvent, useRef, useState } from "react";

/** How far the pointer moves before a press becomes a drag, in pixels. */
const THRESHOLD = 5;
/** Near the ends of the scroll area (`data-scroll`, or `data-scroll="x"` for a row), a drag scrolls it. */
const EDGE = 48;
const SCROLL_STEP = 14;

export interface SpreadDrag {
  /** The spreads being dragged and the gap they would drop into (0 … spreads). */
  ids: number[];
  gap: number | null;
}

/**
 * Drag to reorder spreads with the pointer (not HTML drag and drop, which the desktop webview
 * keeps for files). Press a spread and move: the selection moves when the spread is selected,
 * else that spread alone. Spreads mark their position with `data-spread-index`.
 */
export function useSpreadDrag(
  order: readonly number[],
  selection: readonly number[],
  onStart: (id: number) => void,
  onDrop: (ids: number[], gap: number) => void,
) {
  const press = useRef<{ x: number; y: number; id: number } | null>(null);
  const dragged = useRef(false);
  const [drag, setDrag] = useState<SpreadDrag | null>(null);

  const gapAt = (area: HTMLElement, x: number, y: number): number | null => {
    const hit = document.elementFromPoint(x, y);
    if (hit?.closest("[data-spread-end]")) return order.length;
    const el = hit?.closest<HTMLElement>("[data-spread-index]");
    if (el) {
      const index = Number(el.dataset.spreadIndex);
      const r = el.getBoundingClientRect();
      return x > r.left + r.width / 2 ? index + 1 : index;
    }
    // In a single row, the space between spreads counts too: after those left of the pointer.
    const r = area.getBoundingClientRect();
    if (area.dataset.scroll !== "x" || y < r.top || y > r.bottom) return null;
    let gap = 0;
    for (const item of area.querySelectorAll<HTMLElement>("[data-spread-index]")) {
      const b = item.getBoundingClientRect();
      if (x > b.left + b.width / 2) gap = Number(item.dataset.spreadIndex) + 1;
    }
    return gap;
  };

  const scrollNear = (el: HTMLElement, x: number, y: number) => {
    const area = el.closest<HTMLElement>("[data-scroll]");
    if (!area) return;
    const r = area.getBoundingClientRect();
    const row = area.dataset.scroll === "x";
    const [at, start, end] = row ? [x, r.left, r.right] : [y, r.top, r.bottom];
    const step = at < start + EDGE ? -SCROLL_STEP : at > end - EDGE ? SCROLL_STEP : 0;
    if (step !== 0) area.scrollBy(row ? step : 0, row ? 0 : step);
  };

  return {
    drag,
    /** On a spread's pointerdown. */
    pressSpread: (e: PointerEvent, id: number) => {
      dragged.current = false;
      if (e.button !== 0 || e.shiftKey || e.ctrlKey || e.metaKey) return;
      press.current = { x: e.clientX, y: e.clientY, id };
    },
    /** Pointer handlers for the element holding the spreads. */
    area: {
      onPointerMove: (e: PointerEvent<HTMLElement>) => {
        const p = press.current;
        if (!p) return;
        if (!drag) {
          if (Math.hypot(e.clientX - p.x, e.clientY - p.y) < THRESHOLD) return;
          const ids = selection.includes(p.id)
            ? order.filter((id) => selection.includes(id))
            : [p.id];
          if (!selection.includes(p.id)) onStart(p.id);
          e.currentTarget.setPointerCapture(e.pointerId);
          dragged.current = true;
          setDrag({ ids, gap: gapAt(e.currentTarget, e.clientX, e.clientY) });
          return;
        }
        scrollNear(e.currentTarget, e.clientX, e.clientY);
        const gap = gapAt(e.currentTarget, e.clientX, e.clientY);
        if (gap !== drag.gap) setDrag({ ...drag, gap });
      },
      onPointerUp: () => {
        if (drag && drag.gap !== null) onDrop(drag.ids, drag.gap);
        press.current = null;
        setDrag(null);
      },
      onPointerCancel: () => {
        press.current = null;
        setDrag(null);
      },
    },
    /** True once after a drag, so the click that ends it does not change the selection. */
    takeDragged: () => {
      const was = dragged.current;
      dragged.current = false;
      return was;
    },
  };
}
