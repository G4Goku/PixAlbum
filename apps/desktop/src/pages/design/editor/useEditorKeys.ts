import { useEffect } from "react";
import { type RoomAction, roomKey } from "../../../lib/editor/roomKeys";
import { walking } from "../../../lib/focusWalk";
import { dialogOpen, typingOrDialog } from "../../../lib/keys";
import { useAlbum } from "../../../store/album";
import { actualSize, stepSpread, useEditor, zoomStep } from "../../../store/editor";
import { endNudge } from "../../../store/elements";
import { usePanels } from "../../../store/panels";
import { useProof } from "../../../store/proof";
import { elementKey, elementKeyUp } from "./elementKeys";

/**
 * Keys of the spread editor: Ctrl+0 fits, Ctrl+1 shows actual size, Ctrl+= and Ctrl+- zoom,
 * Ctrl+; shows or hides guides, F or F11 switches full screen, Tab hides or shows the panels,
 * F6 goes to the top bar, PageUp/PageDown and Home/End move between spreads, Esc leaves full
 * screen, then goes back to all spreads, Ctrl+Z undoes and Ctrl+Shift+Z or Ctrl+Y redoes. Element keys
 * (`elementKey`) come first.
 */
export function useEditorKeys(enabled: boolean): void {
  useEffect(() => {
    if (!enabled) return;
    let pressed = false;
    const onPointer = (e: PointerEvent) => {
      pressed = e.buttons !== 0;
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented) return;
      const typing = typingOrDialog(e);
      const at = { dialog: dialogOpen(e), typing, walking: walking(), pressed };
      const room = roomKey(e, at);
      if (room) {
        e.preventDefault();
        makeRoom(room);
        return;
      }
      if (typing) return;
      if (elementKey(e) || handle(e)) e.preventDefault();
    };
    const onBlur = () => {
      pressed = false;
      void endNudge();
    };
    for (const type of POINTER) window.addEventListener(type, onPointer, true);
    window.addEventListener("keydown", onKey);
    window.addEventListener("keyup", elementKeyUp);
    window.addEventListener("blur", onBlur);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("keyup", elementKeyUp);
      window.removeEventListener("blur", onBlur);
      for (const type of POINTER) window.removeEventListener(type, onPointer, true);
      void endNudge();
    };
  }, [enabled]);
}

const POINTER = ["pointerdown", "pointerup", "pointercancel"] as const;

function makeRoom(action: RoomAction): void {
  const panels = usePanels.getState();
  if (action === "full") panels.setFull(!panels.full);
  else if (action === "panels") panels.toggleAll();
  else document.querySelector<HTMLElement>("[data-editor-bar] button")?.focus();
}

function handle(e: KeyboardEvent): boolean {
  const editor = useEditor.getState();
  const album = useAlbum.getState();
  const key = e.key;
  const lower = key.toLowerCase();
  if (e.altKey) return false;
  if (e.ctrlKey || e.metaKey) {
    if ((lower === "z" && e.shiftKey) || (lower === "y" && !e.shiftKey)) {
      void endNudge().then(() => album.redo());
      return true;
    }
    if (lower === "z") {
      void endNudge().then(() => album.undo());
      return true;
    }
    if (key === "0") editor.setView(null);
    else if (key === "1") actualSize();
    else if (key === "=" || key === "+") zoomStep(1);
    else if (key === "-" || key === "_") zoomStep(-1);
    else if (key === ";") editor.toggleGuides();
    else if (lower === "y" && e.shiftKey) useProof.getState().toggle();
    else return false;
    return true;
  }
  if (key === "PageUp" || key === "PageDown") {
    stepSpread(key === "PageUp" ? -1 : 1);
    return true;
  }
  if (key === "Home" || key === "End") {
    const spreads = album.view?.album.spreads ?? [];
    const target = key === "Home" ? spreads[0] : spreads[spreads.length - 1];
    if (target) editor.openSpread(target.id);
    return true;
  }
  if (key === "Escape") {
    const panels = usePanels.getState();
    if (panels.full) panels.setFull(false);
    else editor.closeSpread();
    return true;
  }
  return false;
}
