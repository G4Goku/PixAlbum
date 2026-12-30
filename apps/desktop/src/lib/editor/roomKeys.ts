/** Which key gives the canvas more room: full screen and the panels, as in Photoshop. */

export type RoomAction = "full" | "panels" | "bar";

export interface KeyPress {
  key: string;
  ctrlKey: boolean;
  metaKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  repeat: boolean;
}

/** What the key was pressed over. */
export interface KeyPlace {
  /** A dialog or the palette is open. */
  dialog: boolean;
  /** A text box or list has the keyboard. */
  typing: boolean;
  /** The user moves through buttons with the keyboard, so Tab is theirs. */
  walking: boolean;
  /** A mouse button is down: a drag may be under way. */
  pressed: boolean;
}

/**
 * F and F11 switch full screen, Tab the panels, and F6 takes the keyboard to the top bar. F11
 * and F6 type nothing, so they work in a text box too.
 */
export function roomKey(e: KeyPress, at: KeyPlace): RoomAction | null {
  if (e.ctrlKey || e.metaKey || e.altKey || e.shiftKey || e.repeat) return null;
  if (at.dialog || at.pressed) return null;
  if (e.key === "F11") return "full";
  if (e.key === "F6") return "bar";
  if (at.typing) return null;
  if (e.key.toLowerCase() === "f") return "full";
  return e.key === "Tab" && !at.walking ? "panels" : null;
}
