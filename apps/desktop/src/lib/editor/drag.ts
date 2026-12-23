/** One step of dragging elements on the canvas, shared by the pointer and the canvas bench. */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import type { Box } from "./geometry";
import { type Line, snapBox, type Targets } from "./snap";
import { moveBy } from "./transform";

/** A move in progress: the elements when it started, which of them move, and their box. */
export interface MoveDrag {
  base: readonly Element[];
  ids: ReadonlySet<number>;
  box: Box;
  /** Guides and other elements to snap to. */
  targets: Targets;
}

/**
 * The elements moved by `dx`, `dy` mm from where the drag started (locked ones stay), snapped
 * within `tol` mm unless `snap` is off; `straight` keeps only the larger of the two moves.
 */
export function dragMove(
  g: MoveDrag,
  dx: number,
  dy: number,
  tol: number,
  how: { snap: boolean; straight: boolean },
): { elements: Element[]; lines: Line[] } {
  let mx = dx;
  let my = dy;
  if (how.straight) {
    if (Math.abs(mx) > Math.abs(my)) my = 0;
    else mx = 0;
  }
  const box = { l: g.box.l + mx, t: g.box.t + my, r: g.box.r + mx, b: g.box.b + my };
  const s = how.snap ? snapBox(box, g.targets, tol) : { dx: 0, dy: 0, lines: [] };
  const fx = how.straight && mx === 0 ? 0 : mx + s.dx;
  const fy = how.straight && my === 0 ? 0 : my + s.dy;
  return {
    elements: g.base.map((el) => (g.ids.has(el.id) && !el.locked ? moveBy(el, fx, fy) : el)),
    lines: s.lines,
  };
}
