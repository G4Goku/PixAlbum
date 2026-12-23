/** Elements for the editor's tests. */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import type { Rect } from "./geometry";

const common = {
  rotation: 0,
  opacity: 1,
  shadow: null,
  locked: false,
  hidden: false,
  group: null,
};

export function frame(id: number, rect: Rect, more: Partial<Element> = {}): Element {
  return {
    kind: "photo",
    id,
    rect,
    photo: null,
    crop: { cx: 0.5, cy: 0.5, zoom: 1 },
    border: null,
    radiusMm: 0,
    ...common,
    ...more,
  } as Element;
}

export function shape(
  id: number,
  rect: Rect,
  kind: "rectangle" | "ellipse" | "line",
  more: Partial<Element> = {},
): Element {
  return {
    kind: "shape",
    id,
    rect,
    shape: kind,
    fill: kind === "line" ? null : "#D9D6D0",
    stroke: kind === "line" ? { widthMm: 1, color: "#151417" } : null,
    radiusMm: 0,
    ...common,
    ...more,
  } as Element;
}

export const r = (x: number, y: number, w: number, h: number): Rect => ({ x, y, w, h });

export function text(id: number, rect: Rect, more: Partial<Element> = {}): Element {
  return {
    kind: "text",
    id,
    rect,
    text: "Hello",
    font: "Poppins",
    sizePt: 18,
    color: "#151417",
    align: "left",
    weight: 400,
    italic: false,
    lineHeight: 1.2,
    letterSpacing: 0,
    ...common,
    ...more,
  } as Element;
}
