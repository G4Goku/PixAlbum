/** New elements from the drawing tools. Ids are 0: the album gives them fresh ones. */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import type { Rect } from "./geometry";

export type Tool = "select" | "frame" | "rect" | "ellipse" | "line";
export type DrawTool = Exclude<Tool, "select">;

/** Size of an element made with a click instead of a drag, in millimetres. */
export const CLICK_SIZE: Record<DrawTool, [number, number]> = {
  frame: [60, 40],
  rect: [40, 40],
  ellipse: [40, 40],
  line: [60, 0],
};

/** Shapes start in a quiet warm grey; lines in ink. */
const SHAPE_FILL = "#D9D6D0";
const LINE = { widthMm: 0.5, color: "#151417" };

const common = {
  id: 0,
  opacity: 1,
  shadow: null,
  locked: false,
  hidden: false,
  group: null,
};

export function newElement(tool: DrawTool, rect: Rect, rotation = 0): Element {
  if (tool === "frame") {
    return {
      kind: "photo",
      ...common,
      rect,
      rotation,
      photo: null,
      crop: { cx: 0.5, cy: 0.5, zoom: 1 },
      border: null,
      radiusMm: 0,
    };
  }
  return {
    kind: "shape",
    ...common,
    rect,
    rotation,
    shape: tool === "rect" ? "rectangle" : tool,
    fill: tool === "line" ? null : SHAPE_FILL,
    stroke: tool === "line" ? { ...LINE } : null,
    radiusMm: 0,
  };
}

/** Copies placed `offset` millimetres down and right, for Duplicate. */
export function copies(elements: readonly Element[], offset: number): Element[] {
  return elements.map(
    (e) =>
      ({
        ...e,
        id: 0,
        group: null,
        locked: false,
        rect: { ...e.rect, x: (e.rect.x ?? 0) + offset, y: (e.rect.y ?? 0) + offset },
      }) as Element,
  );
}
