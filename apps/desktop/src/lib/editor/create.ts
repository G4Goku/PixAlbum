/** New elements from the drawing tools. Ids are 0: the album gives them fresh ones. */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { FONTS, MM_PER_PT, type TextElement } from "@pixalbum/renderer";
import type { Rect } from "./geometry";

export type Tool = "select" | "frame" | "text" | "rect" | "ellipse" | "line";
export type DrawTool = Exclude<Tool, "select">;

/** New text boxes: the default family at this size, in ink. */
export const TEXT_SIZE_PT = 18;
const INK = "#151417";

/** Size of an element made with a click instead of a drag, in millimetres. */
export const CLICK_SIZE: Record<DrawTool, [number, number]> = {
  frame: [60, 40],
  text: [60, TEXT_SIZE_PT * MM_PER_PT * 1.2],
  rect: [40, 40],
  ellipse: [40, 40],
  line: [60, 0],
};

/** Shapes start in a quiet warm grey; lines in ink. */
const SHAPE_FILL = "#D9D6D0";
const LINE = { widthMm: 0.5, color: INK };

const common = {
  id: 0,
  opacity: 1,
  shadow: null,
  locked: false,
  hidden: false,
  group: null,
};

/** An empty text box, which takes its text before it joins the spread. */
export function newText(rect: Rect, rotation = 0): TextElement {
  return {
    kind: "text",
    ...common,
    rect,
    rotation,
    text: "",
    font: FONTS.default,
    sizePt: TEXT_SIZE_PT,
    color: INK,
    align: "left",
    weight: 400,
    italic: false,
    lineHeight: 1.2,
    letterSpacing: 0,
  };
}

export function newElement(tool: DrawTool, rect: Rect, rotation = 0): Element {
  if (tool === "text") return newText(rect, rotation);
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
