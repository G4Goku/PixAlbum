import { type PointerEvent, useRef, useState } from "react";

/** How far the pointer moves before a press becomes a drag, in pixels. */
const THRESHOLD = 5;
/** Near the top or bottom of the scroll area, a drag scrolls it. */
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

  const gapAt = (x: number, y: number): number | null => {
    const hit = document.elementFromPoint(x, y);
    if (hit?.closest("[data-spread-end]")) return order.length;
    const el = hit?.closest<HTMLElement>("[data-spread-index]");
    if (!el) return null;
    const index = Number(el.dataset.spreadIndex);
    const r = el.getBoundingClientRect();
    return x > r.left + r.width / 2 ? index + 1 : index;
  };

  const scrollNear = (el: HTMLElement, y: number) => {
    const area = el.closest<HTMLElement>("[data-scroll]");
    if (!area) return;
    const r = area.getBoundingClientRect();
    if (y < r.top + EDGE) area.scrollBy(0, -SCROLL_STEP);
    else if (y > r.bottom - EDGE) area.scrollBy(0, SCROLL_STEP);
  };

  return {
    drag,
    /** On a spread's pointerdown. */
    pressSpread: (e: PointerEvent, id: number) => {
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
          setDrag({ ids, gap: gapAt(e.clientX, e.clientY) });
          return;
        }
        scrollNear(e.currentTarget, e.clientY);
        const gap = gapAt(e.clientX, e.clientY);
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
