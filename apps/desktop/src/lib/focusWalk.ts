/**
 * Whether the user moves through the buttons with Tab (or came to them with F6). The browser's
 * `:focus-visible` cannot tell: it also marks a clicked button once any key is pressed.
 */

let last = "";
let walked = false;

/** Follows the keyboard and the mouse for `walking`; returns the undo. */
export function followFocus(): () => void {
  const onKey = (e: KeyboardEvent) => {
    last = e.key;
  };
  const onPointer = () => {
    last = "";
    walked = false;
  };
  const onFocus = () => {
    walked = last === "Tab" || last === "F6";
  };
  window.addEventListener("keydown", onKey, true);
  window.addEventListener("pointerdown", onPointer, true);
  window.addEventListener("focusin", onFocus, true);
  return () => {
    window.removeEventListener("keydown", onKey, true);
    window.removeEventListener("pointerdown", onPointer, true);
    window.removeEventListener("focusin", onFocus, true);
  };
}

/** True while something the user reached with the keyboard has the focus. */
export const walking = (): boolean => walked && document.activeElement !== document.body;
