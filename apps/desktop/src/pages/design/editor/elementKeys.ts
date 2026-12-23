import type { Tool } from "../../../lib/editor/create";
import { endCrop, startCrop, useCrop } from "../../../store/crop";
import {
  deleteSelected,
  duplicateSelected,
  endNudge,
  nudge,
  restackSelected,
  selectAll,
  useElements,
} from "../../../store/elements";
import { selectedFrame } from "../../../store/framePhotos";
import { selectedText, startTextEdit } from "../../../store/textEdit";

/** Arrow-key nudge, in millimetres (with Shift: the larger step). */
const NUDGE = 1;
const NUDGE_BIG = 10;

const TOOL_KEYS: Record<string, Tool> = {
  v: "select",
  f: "frame",
  t: "text",
  r: "rect",
  e: "ellipse",
  l: "line",
};

const ARROWS: Record<string, [number, number]> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
};

/**
 * Keys for the open spread's elements: Del deletes, the arrows nudge (Shift for 10 mm),
 * Ctrl+D duplicates, Ctrl+A selects all, [ and ] restack (with Ctrl: to the back or front),
 * V F T R E L pick a tool, Esc clears the selection, then the tool. Enter crops the selected
 * photo or edits the selected text; Enter or Esc ends crop mode. True when the key was used.
 */
export function elementKey(e: KeyboardEvent): boolean {
  const els = useElements.getState();
  if (e.key === "Escape" || e.key === "Enter") {
    if (useCrop.getState().frame !== null) {
      void endCrop();
      return true;
    }
    const frame = e.key === "Enter" && !e.ctrlKey && !e.metaKey ? selectedFrame() : null;
    if (frame?.photo) {
      startCrop(frame.id);
      return true;
    }
    const text = e.key === "Enter" && !e.ctrlKey && !e.metaKey ? selectedText() : null;
    if (text && !text.locked) {
      startTextEdit(text);
      return true;
    }
  }
  const some = els.selection.length > 0;
  const key = e.key;
  const mod = e.ctrlKey || e.metaKey;
  if (e.altKey) return false;
  if (mod) {
    const lower = key.toLowerCase();
    if (lower === "a" && !e.shiftKey) selectAll();
    else if (lower === "d" && !e.shiftKey && some) void duplicateSelected();
    else if (key === "[" && some) void restackSelected("back");
    else if (key === "]" && some) void restackSelected("front");
    else return false;
    return true;
  }
  const arrow = ARROWS[key];
  if (arrow) {
    if (!some) return false;
    const step = e.shiftKey ? NUDGE_BIG : NUDGE;
    nudge(arrow[0] * step, arrow[1] * step);
    return true;
  }
  if (key === "Delete" || key === "Backspace") {
    if (!some) return false;
    void deleteSelected();
    return true;
  }
  if (key === "[" || key === "]") {
    if (!some) return false;
    void restackSelected(key === "[" ? "backward" : "forward");
    return true;
  }
  const tool = e.shiftKey ? undefined : TOOL_KEYS[key.toLowerCase()];
  if (tool) {
    els.setTool(tool);
    return true;
  }
  if (key === "Escape") {
    if (some) els.select([]);
    else if (els.tool !== "select") els.setTool("select");
    else return false;
    return true;
  }
  return false;
}

/** A nudge saves when its arrow key is let go, or when the window loses focus. */
export function elementKeyUp(e: KeyboardEvent): void {
  if (ARROWS[e.key]) void endNudge();
}
