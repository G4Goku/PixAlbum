/** Which view tool the mouse has: the tool picked, or the one the held keys lend it. */

import type { Tool } from "./create";

export type ViewTool = "hand" | "zoomIn" | "zoomOut";

export interface HeldKeys {
  space: boolean;
  /** Ctrl, or ⌘ on macOS. */
  ctrl: boolean;
  alt: boolean;
}

/**
 * As in Photoshop: Space lends the hand, Ctrl+Space the zoom, and Alt turns zooming in into
 * zooming out. Null when the mouse works on elements.
 */
export function viewTool(tool: Tool, held: HeldKeys): ViewTool | null {
  if (held.space && (held.ctrl || held.alt)) return held.alt ? "zoomOut" : "zoomIn";
  if (held.space || tool === "hand") return "hand";
  if (tool === "zoom") return held.alt ? "zoomOut" : "zoomIn";
  return null;
}
