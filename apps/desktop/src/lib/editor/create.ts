/** New elements from the drawing tools. Ids are 0: the album gives them fresh ones. */

import type { Element_Serialize as Element } from "@pixalbum/bindings";
import { FONTS, MM_PER_PT, type TextElement } from "@pixalbum/renderer";
import { type Box, elementBox, intersects, type Rect } from "./geometry";
import { copyGroups } from "./layers";
import { moveBy } from "./transform";

export type DrawTool = "frame" | "text" | "rect" | "ellipse" | "line";
/** Hand and zoom move the view and leave the elements alone. */
export type Tool = "select" | DrawTool | "hand" | "zoom";

export const isDrawTool = (tool: Tool): tool is DrawTool =>
  tool !== "select" && tool !== "hand" && tool !== "zoom";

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

/**
 * Unlocked copies placed `offset` millimetres down and right, for Duplicate and Paste. A group
 * copied whole stays a group (a new one, beside `existing`).
 */
export function copies(
  elements: readonly Element[],
  offset: number,
  existing: readonly Element[] = [],
): Element[] {
  const groups = copyGroups(elements, existing);
  return elements.map(
    (e) =>
      ({
        ...e,
        id: 0,
        group: e.group === null ? null : (groups.get(e.group) ?? null),
        locked: false,
        rect: { ...e.rect, x: (e.rect.x ?? 0) + offset, y: (e.rect.y ?? 0) + offset },
      }) as Element,
  );
}

/**
 * `elements` as they are if any of them touches `box`, or else moved together so that their
 * middle is the box's: pasting into a smaller album keeps them on the spread.
 */
export function onto(elements: readonly Element[], box: Box): Element[] {
  if (elements.length === 0 || elements.some((e) => intersects(elementBox(e), box))) {
    return [...elements];
  }
  const all = elements.map(elementBox);
  const l = Math.min(...all.map((b) => b.l));
  const t = Math.min(...all.map((b) => b.t));
  const r = Math.max(...all.map((b) => b.r));
  const b = Math.max(...all.map((b) => b.b));
  const dx = (box.l + box.r) / 2 - (l + r) / 2;
  const dy = (box.t + box.b) / 2 - (t + b) / 2;
  return elements.map((e) => moveBy(e, dx, dy));
}

/** Where the last copy or paste happened: the spread's key and how many steps it was moved. */
export interface PasteMark {
  at: string;
  steps: number;
}

/**
 * How many steps a paste onto spread `here` moves down and right: one more than the last paste
 * there; none for the first paste onto another spread (it keeps its place); one on the spread
 * the elements came from, so a copy never lands exactly on its original.
 */
export function pasteSteps(from: string | null, last: PasteMark | null, here: string): number {
  if (last?.at === here) return last.steps + 1;
  return here === from ? 1 : 0;
}
